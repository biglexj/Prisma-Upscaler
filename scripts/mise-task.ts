#!/usr/bin/env bun
import { publishRelease } from "../../Scripts/releases/aurora-publisher.ts";
import { createHash } from "node:crypto";
import { existsSync, readdirSync, readFileSync, statSync } from "node:fs";
import { resolve, join } from "node:path";

const root = resolve(import.meta.dir, "..");

function readJson(path: string): any {
    return JSON.parse(readFileSync(path, "utf-8"));
}

function sha256(filePath: string): string {
    const buffer = readFileSync(filePath);
    return createHash("sha256").update(buffer).digest("hex");
}

function runCmdSync(cmd: string[], cwd = root): { stdout: string; stderr: string; code: number } {
    const res = Bun.spawnSync(cmd, { cwd, stdout: "pipe", stderr: "pipe" });
    return {
        stdout: res.stdout.toString().trim(),
        stderr: res.stderr.toString().trim(),
        code: res.exitCode ?? 0,
    };
}

const pkg = readJson(join(root, "package.json"));
const appVersion = pkg.version;
const appName = "Prisma Upscaler";
const repository = "biglexj/Prisma-Upscaler";

// --- Toolchains para la prueba de interfaz GPUI (GPUI Kit) ------------------
// GPUI Kit declara MSVC como requisito en Windows, pero en esta maquina el
// toolchain por defecto (gnullvm) compila y enlaza el crate completo sin
// depender de Visual Studio: es la via preferente cuando no hay MSVC.
const GPUI_TOOLCHAIN_MSVC = "stable-x86_64-pc-windows-msvc";
const GPUI_TOOLCHAIN_POR_DEFECTO = "stable-x86_64-pc-windows-gnullvm";

function findVcvars(): string | null {
    const programFilesX86 = process.env["ProgramFiles(x86)"] ?? "C:\\Program Files (x86)";
    const vswhere = join(programFilesX86, "Microsoft Visual Studio", "Installer", "vswhere.exe");
    if (!existsSync(vswhere)) return null;

    const res = runCmdSync([
        vswhere, "-latest", "-products", "*",
        "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
        "-property", "installationPath",
    ]);
    if (res.code !== 0 || !res.stdout) return null;

    const vcvars = join(res.stdout.trim(), "VC", "Auxiliary", "Build", "vcvars64.bat");
    return existsSync(vcvars) ? vcvars : null;
}

/// Ejecuta `vcvars64.bat` y devuelve el entorno que define (PATH, LIB, INCLUDE).
/// Es preferible a encadenar `call vcvars && cargo`: permite invocar cargo con
/// argumentos separados, sin que el interprete de comandos altere las rutas.
function entornoMsvc(vcvars: string): Record<string, string> | null {
    const res = runCmdSync(["cmd.exe", "/d", "/s", "/c", `call "${vcvars}" >nul && set`]);
    if (res.code !== 0 || !res.stdout) return null;

    const entorno: Record<string, string> = {};
    for (const linea of res.stdout.split(/\r?\n/)) {
        const separador = linea.indexOf("=");
        if (separador > 0) entorno[linea.slice(0, separador)] = linea.slice(separador + 1);
    }
    return Object.keys(entorno).length > 0 ? entorno : null;
}

const help = `Prisma Upscaler: mise <dev|build|check|test|release|publish> [opciones]
  dev      Ejecutar GPUI en desarrollo. Usa "dev tauri" para abrir Tauri.
  build    Compilar frontend y binarios Cargo sin instalador.
  check    Verificar tipos del frontend de desktop/ y compilar la workspace Cargo.
  test     Ejecutar las pruebas de la workspace Cargo.
  release  Generar instaladores oficiales (GUI y CLI) en release/.
  publish  [github|all] Publicar en GitHub y sincronizar ficha en Aurora.
  --plan   Mostrar los comandos o el plan sin ejecutar acciones ni escribir.
  --check  Para publish: verificar requisitos locales y remotos sin escribir.

Prueba de interfaz GPUI (GPUI Kit, toolchain MSVC):
  dev gpui    Ejecutar la interfaz GPUI de desktop-gpui/.
  build:gpui  Compilar la ventana de prueba en desktop-gpui/.

Ejemplos:
  mise dev
  mise dev --plan
  mise build --plan
  mise check --plan
  mise test --plan
  mise release --plan
  mise publish --plan
  mise publish github --plan
  mise publish --check
  mise dev tauri
  mise build:gpui --plan
`;

async function handlePublish(args: string[]): Promise<number> {
    const isPlan = args.includes("--plan");
    const isCheck = args.includes("--check");
    const positional = args.filter((arg) => !arg.startsWith("-"));
    const channel = positional[0] ?? "all";

    if (!["all", "github"].includes(channel)) {
        throw new Error(`Canal desconocido: ${channel}. Usa 'github' o 'all'.`);
    }

    const effectiveChannels = channel === "github" ? ["GitHub Releases"] : ["GitHub Releases", "Aurora Web (biglexj.com)"];

    console.log(`\n=== Publicación: ${appName} v${appVersion} ===`);
    console.log(`Repositorio : ${repository}`);
    console.log(`Canales     : ${effectiveChannels.join(" + ")}`);

    if (isPlan) {
        console.log("\n[Plan de publicación]");
        console.log("1. Verificar que el repositorio esté en rama preview limpia y commit en remoto.");
        console.log(`2. Comprobar instaladores locales en release/: Prisma_Upscaler_${appVersion}-setup.exe y CLI.`);
        console.log("3. Validar RELEASE_MESSAGE.md (notas de versión públicas sin secretos).");
        console.log(`4. Crear tag git v${appVersion} y GitHub Release vía gh.`);
        if (channel === "all") {
            console.log("5. Sincronizar metadatos y enlace de descarga en Aurora (https://www.biglexj.com).");
        } else {
            console.log("5. Sincronización con Aurora omitida (canal explícito: github).");
        }
        console.log("\n(--plan completado: no se realizaron cambios ni consultas de red)");
        return 0;
    }

    if (isCheck) {
        console.log("\n[Comprobación de preparación (--check)]");
        let hasErrors = false;

        // 1. Git status & branch
        const branchCheck = runCmdSync(["git", "branch", "--show-current"]);
        const currentBranch = branchCheck.stdout;
        if (currentBranch !== "preview") {
            console.warn(`⚠️  Aviso: La rama actual es '${currentBranch}'. Prisma Upscaler publica desde 'preview'.`);
        } else {
            console.log("✅ Rama 'preview' seleccionada.");
        }

        const gitStatus = runCmdSync(["git", "status", "--porcelain"]);
        if (gitStatus.stdout) {
            console.warn("⚠️  Aviso: El repositorio tiene cambios locales sin confirmar.");
        } else {
            console.log("✅ Árbol Git limpio.");
        }

        // 2. Git tag
        const tagCheck = runCmdSync(["git", "tag", "-l", `v${appVersion}`]);
        if (tagCheck.stdout.includes(`v${appVersion}`)) {
            console.warn(`⚠️  El tag v${appVersion} ya existe localmente.`);
        } else {
            console.log(`✅ Tag v${appVersion} libre localmente.`);
        }

        // 3. Artefactos en release/
        const releaseDir = join(root, "release");
        let foundGui = false;
        if (existsSync(releaseDir)) {
            const files = readdirSync(releaseDir);
            for (const f of files) {
                if (f.startsWith("Prisma_Upscaler") && f.endsWith(".exe")) {
                    const fullPath = join(releaseDir, f);
                    const st = statSync(fullPath);
                    console.log(`✅ Instalador presente: ${f} (${(st.size / 1024 / 1024).toFixed(2)} MB)`);
                    console.log(`   SHA-256: ${sha256(fullPath)}`);
                    foundGui = true;
                }
            }
        }

        if (!foundGui) {
            console.warn(`❌ Instaladores no encontrados en release/Prisma_Upscaler_*.exe. Ejecuta 'mise release' antes de publicar.`);
            hasErrors = true;
        }

        // 4. Notas de versión
        const notesPath = join(root, "RELEASE_MESSAGE.md");
        if (existsSync(notesPath)) {
            console.log("✅ RELEASE_MESSAGE.md presente.");
        } else {
            console.warn("⚠️  RELEASE_MESSAGE.md no encontrado en la raíz.");
        }

        console.log("\n(--check completado: modo solo lectura sin escrituras)");
        return hasErrors ? 1 : 0;
    }

    console.error("\n❌ Publicación bloqueada: Requiere confirmación y autorización explícita para publicar en producción.");
    console.error("   Usa --plan para revisar los pasos previstos o --check para verificar el estado de los artefactos.");
    return 1;
}

export async function main(args = Bun.argv.slice(2)): Promise<number> {
    const [task, ...rest] = args;
    const action = task === "dev" && !rest.includes("tauri") ? "dev:gpui" : task;
    if (!action || action === "--help" || rest.includes("--help")) {
        console.log(help);
        return 0;
    }


    const isPlan = rest.includes("--plan");

    if (action === "dev") {
        const cmd = ["bun", "run", "--cwd", "desktop", "tauri:dev"];
        console.log(`dev tauri ${appName}\nDirectorio: ${root}\nComando: ${cmd.join(" ")}`);
        if (isPlan) return 0;
        const child = Bun.spawn(cmd, { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
        return (await child.exited) ?? 0;
    }

    if (action === "build") {
        const cmdFe = ["bun", "run", "build:web"];
        const cmdCargo = ["cargo", "build", "--release"];
        console.log(`build ${appName}\nDirectorio: ${root}\nComando: ${cmdFe.join(" ")} && ${cmdCargo.join(" ")}`);
        if (isPlan) return 0;

        console.log("\n==> [1/2] Compilando frontend web de desktop/...");
        const resFe = runCmdSync(cmdFe);
        if (resFe.code !== 0) {
            console.error(resFe.stderr || resFe.stdout);
            throw new Error(`Fallo frontend (código ${resFe.code})`);
        }
        console.log("==> [2/2] Compilando binarios Cargo de la workspace...");
        const child = Bun.spawn(cmdCargo, { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
        return (await child.exited) ?? 0;
    }

    if (action === "check") {
        const cmdFe = ["bun", "run", "--cwd", "desktop", "check"];
        const cmdCargo = ["cargo", "check", "--workspace"];
        console.log(`check ${appName}\nDirectorio: ${root}\nComando: ${cmdFe.join(" ")} && ${cmdCargo.join(" ")}`);
        if (isPlan) return 0;

        console.log("\n==> [1/2] Verificando tipos del frontend de desktop/...");
        const resFe = runCmdSync(cmdFe);
        if (resFe.code !== 0) {
            console.error(resFe.stderr || resFe.stdout);
            throw new Error(`Fallo en la verificación de tipos del frontend (código ${resFe.code})`);
        }
        console.log("==> [2/2] Compilando la workspace Cargo (cargo check)...");
        const resBe = runCmdSync(cmdCargo);
        if (resBe.code !== 0) {
            console.error(resBe.stderr || resBe.stdout);
            throw new Error(`Fallo en la verificación de la workspace Cargo (código ${resBe.code})`);
        }
        return 0;
    }

    if (action === "test") {
        const cmd = ["cargo", "test", "--workspace"];
        console.log(`test ${appName}\nDirectorio: ${root}\nComando: ${cmd.join(" ")}`);
        if (isPlan) return 0;

        const res = runCmdSync(cmd);
        if (res.code !== 0) {
            console.error(res.stderr || res.stdout);
            throw new Error(`Fallaron las pruebas de la workspace Cargo (código ${res.code})`);
        }
        return 0;
    }

    if (action === "gpui" || action === "dev:gpui" || action === "build:gpui") {
        const manifest = join(root, "desktop-gpui", "Cargo.toml");
        const ejecutar = action !== "build:gpui";
        const vcvars = findVcvars();

        console.log(`${ejecutar ? "dev gpui" : action} ${appName}\nDirectorio: ${root}\nManifest: ${manifest}`);

        let toolchain = GPUI_TOOLCHAIN_POR_DEFECTO;
        let entorno: Record<string, string> | undefined;

        if (vcvars) {
            const capturado = entornoMsvc(vcvars);
            if (capturado) {
                toolchain = GPUI_TOOLCHAIN_MSVC;
                entorno = capturado;
                console.log(`Entorno MSVC: ${vcvars}`);
            }
        }

        if (!entorno) {
            console.log(`Entorno MSVC no disponible; se usa el toolchain ${GPUI_TOOLCHAIN_POR_DEFECTO}.`);
        }

        // En `cargo run`, el separador `--` va al final: antes pasaria
        // --manifest-path como argumento del binario y no de cargo.
        const args = [
            "cargo", `+${toolchain}`,
            ejecutar ? "run" : "build",
            "--manifest-path", manifest,
            ...(ejecutar ? ["--"] : []),
        ];

        console.log(`Comando: ${args.join(" ")}`);
        if (isPlan) return 0;

        console.log("\n==> Iniciando la interfaz GPUI (GPUI Kit)...");
        const child = Bun.spawn(args, { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit", env: entorno });
        return (await child.exited) ?? 0;
    }

    if (action === "release") {
        const psArgs = ["powershell","-NoProfile","-ExecutionPolicy","Bypass","-File","./scripts/release/build-release.ps1","-LocalOnly"];
        console.log(`release ${appName}\nDirectorio: ${root}\nComando: ${psArgs.join(" ")}`);
        if (isPlan) return 0;

        const child = Bun.spawn(psArgs, { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
        return (await child.exited) ?? 0;
    }

    if (action === "publish") {
        return publishRelease({
            slug: "prisma-upscaler",
            appName: "Prisma Upscaler",
            repository: "biglexj/Prisma-Upscaler",
            version: appVersion,
            versionCode: 10002,
            projectRoot: root,
            primaryAssetPattern: new RegExp(`^Prisma_Upscaler_${appVersion}-setup\\.exe$`, "i"),
            build: async (isPlan) => {
                const psArgs = ["powershell","-NoProfile","-ExecutionPolicy","Bypass","-File","./scripts/release/build-release.ps1","-LocalOnly"];
                if (isPlan) return 0;
                const child = Bun.spawn(psArgs, { cwd: root, stdin: "inherit", stdout: "inherit", stderr: "inherit" });
                return (await child.exited) ?? 0;
            }
        }, rest);
    }

    throw new Error(`Acción desconocida: ${action}. Usa mise dev, mise build, mise release o mise publish.`);
}

if (import.meta.main) {
    const args = process.env.MISE_TASK_NAME
        ? [process.env.MISE_TASK_NAME, ...Bun.argv.slice(2)]
        : Bun.argv.slice(2);
    try {
        process.exit(await main(args));
    } catch (err: any) {
        console.error(err?.message ?? err);
        process.exit(1);
    }
}
