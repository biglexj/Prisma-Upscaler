import React, { useEffect, useState } from "react";
import thirdPartyNotices from "../../../THIRD_PARTY_NOTICES.md?raw";
import { LicenseNotices } from "./LicenseNotices";
import {
  APP_VERSION,
  OFFICIAL_SITE_URL,
  DONATIONS_URL,
  BUYMEACOFFEE_URL,
  AUTHOR_GITHUB_URL,
  REPO_URL,
} from "../services/types";
import { invoke } from "@tauri-apps/api/core";
import {
  X,
  Info,
  Sparkles,
  RefreshCw,
  Heart,
  Coffee,
  ExternalLink,
  Globe,
  Github,
} from "lucide-react";

interface AboutModalProps {
  isOpen: boolean;
  onClose: () => void;
  onCheckUpdates?: () => Promise<"available" | "up-to-date" | "error">;
  isCheckingUpdate?: boolean;
}

export const AboutModal: React.FC<AboutModalProps> = ({
  isOpen,
  onClose,
  onCheckUpdates,
  isCheckingUpdate,
}) => {
  const [updateNotice, setUpdateNotice] = useState<{
    kind: "ok" | "error";
    text: string;
  } | null>(null);

  useEffect(() => {
    if (!isOpen) {
      setUpdateNotice(null);
      return;
    }
    const handleKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, onClose]);

  if (!isOpen) return null;

  const handleOpenUrl = (url: string) => {
    invoke("open_url", { url }).catch(() => {
      window.open(url, "_blank", "noopener,noreferrer");
    });
  };

  return (
    <div className="modal-backdrop" onClick={onClose}>
      <div
        className="modal-card settings-modal-card animate-fade-in"
        onClick={(e) => e.stopPropagation()}
        style={{ maxWidth: 640 }}
      >
        <div className="modal-header">
          <div className="modal-title-row">
            <Info size={20} className="text-primary" />
            <h3 className="modal-title">Acerca de Prisma Upscaler</h3>
          </div>
          <button className="modal-close-btn" onClick={onClose} title="Cerrar">
            <X size={18} />
          </button>
        </div>

        <div className="modal-body settings-tab-content">
          <div className="settings-tab-pane animate-fade-in">
            <div className="about-main-card">
              <div className="about-icon-bubble-lg">
                <img
                  src="/icon/icon.png"
                  alt="Prisma Upscaler Logo"
                  className="about-logo-img-lg"
                />
              </div>
              <div className="about-main-text">
                <h3 className="about-hero-name">Prisma Upscaler Desktop</h3>
                <p className="about-hero-tagline">
                  Escalado espacial y neuronal para arte digital, anime y fotografía con aceleración por GPU.
                </p>
                <div className="about-badges-row">
                  <span className="about-badge version">v{APP_VERSION}</span>
                  <span className="about-badge platform">Windows 64-bit</span>
                  <span className="about-badge license">Licencia MIT</span>
                  <span className="about-badge author">biglexj © 2026</span>
                </div>
              </div>
            </div>

            <details className="about-license-details">
              <summary>Licencias y componentes de terceros</summary>
              <LicenseNotices text={thirdPartyNotices} />
            </details>

            {onCheckUpdates && (
              <div className="about-updates-box">
                <div className="about-updates-info">
                  <Sparkles size={16} className="text-primary" />
                  <div>
                    <span className="updates-title">Actualizaciones del Sistema</span>
                    <span className="updates-subtext">
                      {updateNotice ? (
                        <span
                          style={{
                            color:
                              updateNotice.kind === "error"
                                ? "var(--accent-rose, #f43f5e)"
                                : "var(--accent-cyan)",
                            fontWeight: 600,
                          }}
                        >
                          {updateNotice.text}
                        </span>
                      ) : (
                        "Comprueba nuevas versiones y mejoras neuronales en GitHub Releases"
                      )}
                    </span>
                  </div>
                </div>
                <button
                  type="button"
                  className="btn-primary check-update-action-btn"
                  onClick={async () => {
                    setUpdateNotice(null);
                    const result = await onCheckUpdates();
                    if (result === "up-to-date") {
                      setUpdateNotice({
                        kind: "ok",
                        text: `No hay actualizaciones disponibles (v${APP_VERSION})`,
                      });
                    } else if (result === "error") {
                      setUpdateNotice({
                        kind: "error",
                        text: "No se pudo comprobar actualizaciones en este momento",
                      });
                    }
                  }}
                  disabled={isCheckingUpdate}
                >
                  <RefreshCw
                    size={14}
                    className={isCheckingUpdate ? "animate-spin" : ""}
                  />
                  <span>
                    {isCheckingUpdate ? "Comprobando…" : "Buscar actualizaciones"}
                  </span>
                </button>
              </div>
            )}

            <div className="about-support-section">
              <div className="about-support-header">
                <Heart size={15} className="text-pink" />
                <h4>Apoyo Oficial & Canales de la Comunidad</h4>
              </div>
              <p className="about-support-desc">
                Prisma Upscaler es un proyecto de código abierto desarrollado con dedicación por{" "}
                <strong>biglexj</strong>. Si la aplicación te resulta útil en tus creaciones o flujos de trabajo, puedes apoyar el desarrollo continuo:
              </p>

              <div className="about-donation-grid">
                <a
                  href={DONATIONS_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="donation-card primary"
                  onClick={(e) => {
                    e.preventDefault();
                    handleOpenUrl(DONATIONS_URL);
                  }}
                  title="Donaciones directas vía Yape, Plin o transferencias"
                >
                  <Heart size={18} className="text-pink" />
                  <div className="donation-card-text">
                    <strong>Donaciones Oficiales</strong>
                    <span>Yape, Plin y transferencias directas</span>
                  </div>
                  <ExternalLink size={14} className="donation-ext-icon" />
                </a>

                <a
                  href={BUYMEACOFFEE_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="donation-card coffee"
                  onClick={(e) => {
                    e.preventDefault();
                    handleOpenUrl(BUYMEACOFFEE_URL);
                  }}
                  title="Apoyo internacional en Buy Me a Coffee"
                >
                  <Coffee size={18} className="text-amber" />
                  <div className="donation-card-text">
                    <strong>Buy Me a Coffee</strong>
                    <span>Apoyo para café y servidores</span>
                  </div>
                  <ExternalLink size={14} className="donation-ext-icon" />
                </a>
              </div>

              <div className="about-social-links-row">
                <a
                  href={OFFICIAL_SITE_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="about-social-chip"
                  onClick={(e) => {
                    e.preventDefault();
                    handleOpenUrl(OFFICIAL_SITE_URL);
                  }}
                >
                  <Globe size={14} />
                  <span>biglexj.com</span>
                </a>

                <a
                  href={AUTHOR_GITHUB_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="about-social-chip"
                  onClick={(e) => {
                    e.preventDefault();
                    handleOpenUrl(AUTHOR_GITHUB_URL);
                  }}
                >
                  <Github size={14} />
                  <span>@biglexj</span>
                </a>

                <a
                  href={REPO_URL}
                  target="_blank"
                  rel="noreferrer"
                  className="about-social-chip"
                  onClick={(e) => {
                    e.preventDefault();
                    handleOpenUrl(REPO_URL);
                  }}
                >
                  <ExternalLink size={14} />
                  <span>Repositorio Prisma Upscaler</span>
                </a>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};
