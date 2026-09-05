import React, { useState, useRef, useEffect, useCallback } from "react";
import {
  FolderOpen,
  ZoomIn,
  ZoomOut,
  RotateCcw,
  Sparkles,
  Maximize2,
  Clock,
  FileCheck,
} from "lucide-react";
import { invoke } from "@tauri-apps/api/core";

interface ImageComparatorProps {
  originalSrc: string;
  upscaledSrc: string;
  originalFileName: string;
  outputPath: string;
  durationSecs: number;
  scale: number;
  modelName: string;
  onReset: () => void;
}

export const ImageComparator: React.FC<ImageComparatorProps> = ({
  originalSrc,
  upscaledSrc,
  originalFileName,
  outputPath,
  durationSecs,
  scale,
  modelName,
  onReset,
}) => {
  const [sliderPosition, setSliderPosition] = useState<number>(50);
  const [isDragging, setIsDragging] = useState<boolean>(false);
  const [zoom, setZoom] = useState<number>(1);
  const [pan, setPan] = useState<{ x: number; y: number }>({ x: 0, y: 0 });
  const [isPanning, setIsPanning] = useState<boolean>(false);
  const [startPan, setStartPan] = useState<{ x: number; y: number }>({ x: 0, y: 0 });

  const containerRef = useRef<HTMLDivElement>(null);

  const handleMouseDown = (e: React.MouseEvent) => {
    // Si se pulsa cerca del slider, arrastrar slider; si es con botón central o Shift, pan
    if (e.button === 1 || e.shiftKey) {
      setIsPanning(true);
      setStartPan({ x: e.clientX - pan.x, y: e.clientY - pan.y });
    } else {
      setIsDragging(true);
      updateSliderPos(e.clientX);
    }
  };

  const updateSliderPos = useCallback((clientX: number) => {
    if (!containerRef.current) return;
    const rect = containerRef.current.getBoundingClientRect();
    const x = clientX - rect.left;
    const percentage = Math.max(0, Math.min(100, (x / rect.width) * 100));
    setSliderPosition(percentage);
  }, []);

  const handleMouseMove = useCallback(
    (e: MouseEvent) => {
      if (isDragging) {
        updateSliderPos(e.clientX);
      } else if (isPanning) {
        setPan({
          x: e.clientX - startPan.x,
          y: e.clientY - startPan.y,
        });
      }
    },
    [isDragging, isPanning, startPan, updateSliderPos]
  );

  const handleMouseUp = useCallback(() => {
    setIsDragging(false);
    setIsPanning(false);
  }, []);

  useEffect(() => {
    if (isDragging || isPanning) {
      window.addEventListener("mousemove", handleMouseMove);
      window.addEventListener("mouseup", handleMouseUp);
    }
    return () => {
      window.removeEventListener("mousemove", handleMouseMove);
      window.removeEventListener("mouseup", handleMouseUp);
    };
  }, [isDragging, isPanning, handleMouseMove, handleMouseUp]);

  const handleWheel = (e: React.WheelEvent) => {
    e.preventDefault();
    const delta = e.deltaY > 0 ? -0.15 : 0.15;
    setZoom((prev) => Math.max(0.5, Math.min(4.0, prev + delta)));
  };

  const handleOpenFolder = async () => {
    try {
      await invoke("show_in_folder", { filePath: outputPath });
    } catch (e) {
      console.error("Error abriendo carpeta:", e);
    }
  };

  return (
    <div className="comparator-wrapper animate-fade-in">
      {/* Barra superior de herramientas */}
      <div className="comparator-toolbar">
        <div className="toolbar-info">
          <span className="file-name-badge" title={originalFileName}>
            {originalFileName}
          </span>
          <span className="stat-pill success">
            <Sparkles size={13} /> {scale}x • {modelName}
          </span>
          <span className="stat-pill">
            <Clock size={13} /> {durationSecs.toFixed(2)}s en GPU
          </span>
        </div>

        <div className="toolbar-controls">
          {/* Zoom controls */}
          <div className="zoom-btn-group">
            <button
              className="tool-btn"
              onClick={() => setZoom((z) => Math.max(0.5, z - 0.25))}
              title="Alejar (Zoom -)"
            >
              <ZoomOut size={15} />
            </button>
            <span className="zoom-text">{Math.round(zoom * 100)}%</span>
            <button
              className="tool-btn"
              onClick={() => setZoom((z) => Math.min(4, z + 0.25))}
              title="Acercar (Zoom +)"
            >
              <ZoomIn size={15} />
            </button>
            <button
              className="tool-btn"
              onClick={() => {
                setZoom(1);
                setPan({ x: 0, y: 0 });
              }}
              title="Restablecer vista"
            >
              <RotateCcw size={15} />
            </button>
          </div>

          <button className="tool-btn primary" onClick={handleOpenFolder}>
            <FolderOpen size={15} />
            <span>Abrir en carpeta</span>
          </button>
        </div>
      </div>

      {/* Contenedor central del comparador interactivo */}
      <div
        ref={containerRef}
        className="comparator-viewport"
        onMouseDown={handleMouseDown}
        onWheel={handleWheel}
        style={{ cursor: isPanning ? "grabbing" : "ew-resize" }}
      >
        <div
          className="images-canvas"
          style={{
            transform: `translate(${pan.x}px, ${pan.y}px) scale(${zoom})`,
            transformOrigin: "center center",
          }}
        >
          {/* Imagen Escalada (Fondo / Base completa) */}
          <img
            src={upscaledSrc}
            alt="Upscaled"
            className="comparator-img upscaled"
            draggable={false}
          />

          {/* Imagen Original (Recortada por el slider) */}
          <div
            className="original-clip-wrapper"
            style={{ width: `${sliderPosition}%` }}
          >
            <img
              src={originalSrc}
              alt="Original"
              className="comparator-img original"
              draggable={false}
            />
          </div>

          {/* Línea divisoria y tirador del slider */}
          <div
            className="slider-divider"
            style={{ left: `${sliderPosition}%` }}
          >
            <div className="slider-handle">
              <div className="slider-arrow left">‹</div>
              <div className="slider-arrow right">›</div>
            </div>
          </div>
        </div>

        {/* Etiquetas flotantes Antes y Después */}
        <div className="comparison-badge before">
          <span>ORIGINAL</span>
        </div>
        <div className="comparison-badge after">
          <span>{scale}X ULTRA HD</span>
        </div>
      </div>

      {/* Footer informativo */}
      <div className="comparator-footer">
        <div className="footer-path-row">
          <FileCheck size={14} className="text-emerald" />
          <span className="footer-label">Guardado en:</span>
          <span className="footer-path" title={outputPath}>
            {outputPath}
          </span>
        </div>
        <button className="new-image-link" onClick={onReset}>
          Escalar otra imagen
        </button>
      </div>
    </div>
  );
};
