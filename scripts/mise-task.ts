#!/usr/bin/env bun
import { publishRelease } from "../../Scripts/releases/aurora-publisher.ts";
import { createHash } from "node:crypto";
import { existsSync, readFileSync } from "node:fs";
import { resolve, join } from "node:path";

const root = resolve(import.meta.dir, "..");
const manifest = readFileSync(join(root, "Cargo.toml"), "utf-8");
const version = /^\[workspace\.package\]\s*\r?\nversion\s*=\s*"([^"]+)"/m.exec(manifest)?.[1];
const appName = "Prisma Upscaler";
const repository = "biglexj/Prisma-Upscaler";
const releaseCommand = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass",
    "-File", "./scripts/release/build-release.ps1", "-LocalOnly"];

function capture(cmd: string[]) {
    const result = Bun.spawnSync(cmd, { cwd: root, stdout: "pipe", stderr: "pipe" });
    return { code: result.exitCode, stdout: result.stdout.toString().trim() };
}

function windowsToolchain() {
    const x86 = process.env["ProgramFiles(x86)"] ?? "C:\\Program Files (x86)";
    const vswhere = join(x86, "Microsoft Visual Studio", "Installer", "vswhere.exe");
    if (existsSync(vswhere)) {
        const result = capture([vswhere, "-latest", "-products", "*", "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"]);
        const vcvars = join(result.stdout, "VC", "Auxiliary", "Build", "vcvars64.bat");
        if (result.code === 0 && result.stdout && existsSync(vcvars)) {
            const vars = capture(["cmd.exe", "/d", "/s", "/c", `call "${vcvars}" >nul && set`]);
            if (vars.code === 0 && vars.stdout) {
                const env: Record<string, string> = {};
                for (const line of vars.stdout.split(/\r?\n/)) {
                    const separator = line.indexOf("=");
                    if (separator > 0) env[line.slice(0, separator)] = line.slice(separator + 1);
                }
                return { toolchain: "+stable-x86_64-pc-windows-msvc", env };
            }
        }
    }
    return { toolchain: "+stable-x86_64-pc-windows-gnullvm", env: undefined };
}

async function run(cmd: string[], env?: Record<string, string>) {
    const child = Bun.spawn(cmd, { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit", env });
    return (await child.exited) ?? 0;
}

export async function main(args = Bun.argv.slice(2)): Promise<number> {
    const [action, ...rest] = args;
    if (!action || action === "--help" || rest.includes("--help")) {
        console.log("Prisma Upscaler · mise <dev|build|check|test|release|publish> [--plan]");
        return 0;
    }
    const plan = rest.includes("--plan");
    const dev = action === "dev";
    if (dev || ["build", "build:desktop", "check", "test"].includes(action)) {
        if (rest.includes("tauri")) throw new Error("La interfaz Tauri se conserva en la rama v-tauri.");
        const windows = process.platform === "win32" ? windowsToolchain() : undefined;
        const desktop = dev || action === "build:desktop";
        if (desktop && !windows) throw new Error("La aplicación GPUI se compila para Windows.");
        const task = dev ? "run" : action === "build:desktop" ? "build" : action;
        const scope = desktop
            ? ["-p", "prisma-upscaler-desktop"]
            : ["--workspace", ...(windows ? [] : ["--exclude", "prisma-upscaler-desktop"])];
        const cmd = ["cargo", ...(windows ? [windows.toolchain] : []), task, ...scope,
            ...(action === "build" || rest.includes("--release") ? ["--release"] : []),
            ...(rest.includes("--locked") ? ["--locked"] : [])];
        console.log(`${appName} · ${cmd.join(" ")}`);
        return plan ? 0 : run(cmd, windows?.env);
    }

    if (action === "release") {
        console.log(`release · ${releaseCommand.join(" ")}`);
        return plan ? 0 : run([...releaseCommand, ...rest]);
    }

    if (action === "publish") {
        if (!version) throw new Error("Falta la versión de la workspace en Cargo.toml.");
        const tag = `v${version}`;
        const checking = rest.includes("--check");
        const confirming = rest.includes("--confirm") || rest.includes("--yes");
        if (!plan && (checking || confirming) && !rest.includes("--local-only")) {
            const local = capture(["git", "rev-parse", "--verify", `refs/tags/${tag}^{commit}`]);
            const head = capture(["git", "rev-parse", "HEAD"]);
            const dirty = capture(["git", "status", "--porcelain"]);
            const remote = capture(["git", "ls-remote", "--tags", "origin", `refs/tags/${tag}`]);
            const branch = capture(["git", "branch", "--show-current"]);
            const remoteBranch = branch.stdout
                ? capture(["git", "ls-remote", "--heads", "origin", `refs/heads/${branch.stdout}`])
                : undefined;
            const visibility = rest.includes("github")
                ? null
                : capture(["gh", "repo", "view", repository, "--json", "visibility", "--jq", ".visibility"]);
            const blockers = [
                local.code === 0 && local.stdout !== head.stdout ? `El tag local ${tag} apunta a otro commit.` : null,
                dirty.stdout ? "Hay cambios locales sin commit." : null,
                remote.code !== 0 || remote.stdout ? `No se pudo confirmar que ${tag} esté libre en origin.` : null,
                remoteBranch?.code !== 0 || remoteBranch.stdout.split(/\s+/)[0] !== head.stdout
                    ? "El commit actual debe estar sincronizado con su rama remota."
                    : null,
                visibility && visibility.stdout !== "PUBLIC"
                    ? "La ficha web enlaza a GitHub y necesita descargas públicas."
                    : null,
                ...validarArtefactos(version),
            ].filter(Boolean);
            blockers.forEach((msg) => console.error(msg));
            if (blockers.length && !checking) return 1;
            const resultado = await publicar(version, rest, checking);
            return blockers.length ? 1 : resultado;
        }
        return publicar(version, rest, checking);
    }

    throw new Error(`Tarea desconocida: ${action}.`);
}

function validarArtefactos(version: string): string[] {
    const release = join(root, "release");
    const lista = join(release, "SHA256SUMS.txt");
    if (!existsSync(lista)) return ["Falta release/SHA256SUMS.txt."];
    const hashes = new Map(
        readFileSync(lista, "utf-8").trim().split(/\r?\n/).map((line) => line.split(/\s+/, 2).reverse() as [string, string]),
    );
    const nombres = [
        `Prisma_Upscaler_${version}-setup.exe`,
        `Prisma_Upscaler_CLI_${version}-setup.exe`,
    ];
    return nombres.flatMap((nombre) => {
        const path = join(release, nombre);
        if (!existsSync(path)) return [`Falta ${nombre}.`];
        const hash = createHash("sha256").update(readFileSync(path)).digest("hex");
        return hashes.get(nombre)?.toLowerCase() === hash ? [] : [`SHA-256 no coincide para ${nombre}.`];
    });
}

function publicar(version: string, args: string[], checking: boolean) {
    const escaped = version.replaceAll(".", "\\.");
    return publishRelease({
        slug: "prisma-upscaler",
        appName,
        repository,
        version,
        projectRoot: root,
        primaryAssetPattern: new RegExp(`^Prisma_Upscaler_${escaped}-setup\\.exe$`, "i"),
        additionalAssetPatterns: [
            new RegExp(`^Prisma_Upscaler_CLI_${escaped}-setup\\.exe$`, "i"),
        ],
        build: checking ? undefined : async (plan) => plan ? 0 : run(releaseCommand),
    }, args);
}

if (import.meta.main) {
    const args = process.env.MISE_TASK_NAME
        ? [process.env.MISE_TASK_NAME, ...Bun.argv.slice(2)]
        : Bun.argv.slice(2);
    try {
        process.exit(await main(args));
    } catch (error) {
        console.error(error instanceof Error ? error.message : error);
        process.exit(1);
    }
}
