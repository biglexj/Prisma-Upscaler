import React from "react";
import { UploadCloud, Image as ImageIcon, Clipboard, Sparkles } from "lucide-react";

interface DropZoneProps {
  onSelectFile: () => void;
  isDraggingOver: boolean;
}

export const DropZone: React.FC<DropZoneProps> = ({
  onSelectFile,
  isDraggingOver,
}) => {
  return (
    <div
      className={`dropzone-container ${isDraggingOver ? "dragging-over" : ""}`}
      onClick={onSelectFile}
    >
      <div className="dropzone-card animate-fade-in">
        <div className="dropzone-icon-bubble">
          <UploadCloud size={44} className="dropzone-icon" />
        </div>

        <h2 className="dropzone-title">Selecciona una imagen</h2>
        <p className="dropzone-subtitle">
          Selecciona o arrastra y suelta una imagen PNG, JPG, JPEG o WEBP.
        </p>

        <div className="dropzone-badges-row">
          <span className="dropzone-chip">
            <Clipboard size={13} /> Presiona <strong>Ctrl+V</strong> para pegar
          </span>
          <span className="dropzone-chip">
            <ImageIcon size={13} /> Hasta 100 MB
          </span>
          <span className="dropzone-chip highlight">
            <Sparkles size={13} /> GPU Remota NVIDIA
          </span>
        </div>

        <button
          className="dropzone-browse-btn"
          onClick={(e) => {
            e.stopPropagation();
            onSelectFile();
          }}
        >
          Explorar archivos
        </button>
      </div>
    </div>
  );
};
