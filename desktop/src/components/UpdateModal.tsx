import React from "react";
import { UpdateRelease, APP_VERSION } from "../services/types";
import { renderCleanReleaseNotes } from "../services/updater";
import { Sparkles, Download, X, ExternalLink, ArrowRight } from "lucide-react";

interface UpdateModalProps {
  isOpen: boolean;
  onClose: () => void;
  release: UpdateRelease | null;
}

export const UpdateModal: React.FC<UpdateModalProps> = ({
  isOpen,
  onClose,
  release,
}) => {
  if (!isOpen || !release) return null;

  const cleanNotes = renderCleanReleaseNotes(release.body);

  const handleDownload = () => {
    window.open(release.downloadUrl, "_blank");
  };

  const handleOpenReleasePage = () => {
    window.open(release.releasePageUrl, "_blank");
  };

  return (
    <div className="modal-backdrop update-modal-backdrop" onClick={onClose}>
      <div
        className="modal-card update-modal-card animate-fade-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal-header">
          <div className="modal-title-row">
            <div className="update-icon-badge">
              <img
                src="/icon/icon.png"
                alt="Prisma Upscaler"
                className="update-logo-img"
              />
            </div>
            <div>
              <h3 className="modal-title">Actualización Disponible</h3>
              <span className="update-modal-sub">Prisma Upscaler Desktop</span>
            </div>
          </div>
          <button className="modal-close-btn" onClick={onClose} title="Cerrar">
            <X size={18} />
          </button>
        </div>

        <div className="modal-body update-modal-body">
          {/* Version badge comparison */}
          <div className="update-version-row">
            <div className="version-pill current-version">
              <span>Actual: v{APP_VERSION}</span>
            </div>
            <ArrowRight size={16} className="text-muted" />
            <div className="version-pill new-version">
              <span>Nueva: v{release.version}</span>
            </div>
          </div>

          {/* Release notes container */}
          <div className="update-notes-container">
            <h4 className="update-notes-title">Novedades y Mejoras</h4>
            <div className="update-notes-scroll">
              <pre className="update-notes-text">{cleanNotes}</pre>
            </div>
          </div>

          <div className="update-info-note">
            <span>
              💡 El paquete ejecutable unificado (.exe) se descargará directamente desde los servidores seguros de GitHub Releases.
            </span>
          </div>
        </div>

        <div className="modal-footer update-modal-footer">
          <button className="btn-secondary" onClick={handleOpenReleasePage}>
            <ExternalLink size={14} />
            <span>Ver en GitHub</span>
          </button>
          <div className="modal-footer-right">
            <button className="btn-secondary" onClick={onClose}>
              Más tarde
            </button>
            <button className="btn-primary update-btn" onClick={handleDownload}>
              <Download size={15} />
              <span>Descargar v{release.version}</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
