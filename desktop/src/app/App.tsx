import React, { useState, useEffect, useCallback } from "react";
import { Header } from "../components/Header";
import { Sidebar } from "../components/Sidebar";
import { DropZone } from "../components/DropZone";
import { ImageComparator } from "../components/ImageComparator";
import { BatchView } from "../components/BatchView";
import { SettingsModal } from "../components/SettingsModal";
import { AIModel, BatchItem, ServerHealth } from "../services/types";
import {
  checkServerHealth,
  DEFAULT_MODELS,
  upscaleFileWithServer,
} from "../services/api";
import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import "./App.css";

export const App: React.FC = () => {
  // Configuración del servidor
  const [serverUrl, setServerUrl] = useState<string>(() => {
    return localStorage.getItem("prisma_upscaler_url") || "http://192.168.1.251:8085";
  });
  const [apiToken, setApiToken] = useState<string>(() => {
    return localStorage.getItem("prisma_upscaler_token") || "";
  });
  const [serverHealth, setServerHealth] = useState<ServerHealth | null>(null);
  const [models] = useState<AIModel[]>(DEFAULT_MODELS);
  const [selectedModel, setSelectedModel] = useState<string>("realesrgan-x4plus-anime");
  const [scale, setScale] = useState<2 | 3 | 4>(4);

  // Modos y rutas
  const [isBatchMode, setIsBatchMode] = useState<boolean>(false);
  const [selectedFilePath, setSelectedFilePath] = useState<string | null>(null);
  const [selectedFolderPath, setSelectedFolderPath] = useState<string | null>(null);
  const [customOutputDir, setCustomOutputDir] = useState<string | null>(null);

  // Datos para visualización de imagen única
  const [originalDataUrl, setOriginalDataUrl] = useState<string | null>(null);
  const [upscaledDataUrl, setUpscaledDataUrl] = useState<string | null>(null);
  const [upscaledResult, setUpscaledResult] = useState<{
    outputPath: string;
    durationSecs: number;
  } | null>(null);

  // Datos para procesamiento por lotes
  const [batchItems, setBatchItems] = useState<BatchItem[]>([]);

  // Estados de interfaz
  const [isProcessing, setIsProcessing] = useState<boolean>(false);
  const [isSettingsOpen, setIsSettingsOpen] = useState<boolean>(false);
  const [isDraggingOver, setIsDraggingOver] = useState<boolean>(false);

  // 1. Obtener URL inicial por defecto desde Tauri si no está en localStorage
  useEffect(() => {
    if (!localStorage.getItem("prisma_upscaler_url")) {
      invoke<string>("get_default_server_url")
        .then((url) => {
          if (url) {
            setServerUrl(url);
            localStorage.setItem("prisma_upscaler_url", url);
          }
        })
        .catch(() => {});
    }
  }, []);

  // 2. Health check periódico
  const refreshHealth = useCallback(async () => {
    const health = await checkServerHealth(serverUrl);
    setServerHealth(health);
  }, [serverUrl]);

  useEffect(() => {
    refreshHealth();
    const interval = setInterval(refreshHealth, 15000);
    return () => clearInterval(interval);
  }, [refreshHealth]);

  // 3. Guardar configuración en localStorage
  const handleSaveServerUrl = (url: string) => {
    setServerUrl(url);
    localStorage.setItem("prisma_upscaler_url", url);
  };

  const handleSaveApiToken = (token: string) => {
    setApiToken(token);
    localStorage.setItem("prisma_upscaler_token", token);
  };

  // 4. Seleccionar archivo individual
  const handleSelectFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Imágenes",
            extensions: ["png", "jpg", "jpeg", "webp"],
          },
        ],
      });

      if (selected && typeof selected === "string") {
        loadFileForPreview(selected);
      }
    } catch (err) {
      console.error("Error seleccionando archivo:", err);
    }
  };

  const loadFileForPreview = async (filePath: string) => {
    setSelectedFilePath(filePath);
    setUpscaledResult(null);
    setUpscaledDataUrl(null);
    try {
      const dataUrl: string = await invoke("read_image_data_url", { filePath });
      setOriginalDataUrl(dataUrl);
    } catch (err) {
      console.error("Error cargando vista previa de imagen:", err);
    }
  };

  // 5. Seleccionar carpeta para aumento por lotes
  const handleSelectFolder = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
      });

      if (selected && typeof selected === "string") {
        setSelectedFolderPath(selected);
        const imagePaths: string[] = await invoke("list_images_in_dir", {
          dirPath: selected,
        });

        const items: BatchItem[] = imagePaths.map((p, idx) => ({
          id: `${idx}-${p}`,
          filePath: p,
          fileName: p.split(/[\\/]/).pop() || "image",
          status: "pending",
        }));

        setBatchItems(items);
      }
    } catch (err) {
      console.error("Error seleccionando directorio:", err);
    }
  };

  // 6. Seleccionar directorio de salida
  const handleSelectOutputDir = async () => {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
      });
      if (selected && typeof selected === "string") {
        setCustomOutputDir(selected);
      }
    } catch (err) {
      console.error("Error seleccionando carpeta de salida:", err);
    }
  };

  // 7. Pegar imagen desde portapapeles con Ctrl+V
  useEffect(() => {
    const handlePaste = async (e: ClipboardEvent) => {
      const items = e.clipboardData?.items;
      if (!items) return;

      for (let i = 0; i < items.length; i++) {
        if (items[i].type.startsWith("image/")) {
          const file = items[i].getAsFile();
          if (file) {
            const reader = new FileReader();
            reader.onload = () => {
              setOriginalDataUrl(reader.result as string);
              setSelectedFilePath("Imagen_del_Portapapeles.png");
              setUpscaledResult(null);
              setUpscaledDataUrl(null);
            };
            reader.readAsDataURL(file);
          }
          break;
        }
      }
    };

    window.addEventListener("paste", handlePaste);
    return () => window.removeEventListener("paste", handlePaste);
  }, []);

  // 8. Iniciar proceso de escalado (Individual o Lote)
  const handleStartUpscale = async () => {
    if (isProcessing) return;

    if (isBatchMode) {
      // Proceso por lotes
      if (batchItems.length === 0) return;
      setIsProcessing(true);

      const updated = [...batchItems];
      for (let i = 0; i < updated.length; i++) {
        updated[i] = { ...updated[i], status: "processing" };
        setBatchItems([...updated]);

        try {
          const res = await upscaleFileWithServer(
            serverUrl,
            updated[i].filePath,
            scale,
            selectedModel,
            apiToken,
            customOutputDir
          );
          updated[i] = {
            ...updated[i],
            status: "done",
            durationSecs: res.durationSecs,
            outputPath: res.outputPath,
          };
        } catch (err: any) {
          updated[i] = {
            ...updated[i],
            status: "error",
            errorMessage: err.message || "Error",
          };
        }
        setBatchItems([...updated]);
      }
      setIsProcessing(false);
    } else {
      // Proceso individual
      if (!selectedFilePath) return;
      setIsProcessing(true);

      try {
        const res = await upscaleFileWithServer(
          serverUrl,
          selectedFilePath,
          scale,
          selectedModel,
          apiToken,
          customOutputDir
        );

        const upscaledUrl: string = await invoke("read_image_data_url", {
          filePath: res.outputPath,
        });

        setUpscaledDataUrl(upscaledUrl);
        setUpscaledResult({
          outputPath: res.outputPath,
          durationSecs: res.durationSecs,
        });
      } catch (err: any) {
        alert(`Error durante el escalado: ${err.message}`);
      } finally {
        setIsProcessing(false);
      }
    }
  };

  // Drag & drop handlers
  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDraggingOver(true);
  };
  const handleDragLeave = () => setIsDraggingOver(false);
  const handleDrop = async (e: React.DragEvent) => {
    e.preventDefault();
    setIsDraggingOver(false);
    const files = e.dataTransfer.files;
    if (files.length > 0) {
      const file = files[0];
      // @ts-ignore
      const nativePath = file.path || file.name;
      if (nativePath && nativePath.includes(".")) {
        loadFileForPreview(nativePath);
      }
    }
  };

  const activeModelObj = models.find((m) => m.id === selectedModel) || models[0];

  return (
    <div
      className="app-container"
      onDragOver={handleDragOver}
      onDragLeave={handleDragLeave}
      onDrop={handleDrop}
    >
      <Header
        serverHealth={serverHealth}
        serverUrl={serverUrl}
        onOpenSettings={() => setIsSettingsOpen(true)}
      />

      <div className="main-layout">
        <Sidebar
          isBatchMode={isBatchMode}
          onToggleBatchMode={setIsBatchMode}
          onSelectFile={handleSelectFile}
          onSelectFolder={handleSelectFolder}
          selectedFilePath={selectedFilePath}
          selectedFolderPath={selectedFolderPath}
          batchCount={batchItems.length}
          models={models}
          selectedModel={selectedModel}
          onSelectModel={setSelectedModel}
          scale={scale}
          onSelectScale={setScale}
          customOutputDir={customOutputDir}
          onSelectOutputDir={handleSelectOutputDir}
          onClearOutputDir={() => setCustomOutputDir(null)}
          isProcessing={isProcessing}
          onStartUpscale={handleStartUpscale}
          isServerOnline={serverHealth?.status === "ready"}
        />

        <main className="viewport-container">
          {isBatchMode ? (
            <BatchView
              folderPath={selectedFolderPath || "Ninguna carpeta seleccionada"}
              items={batchItems}
              isProcessing={isProcessing}
              outputFolder={
                customOutputDir ||
                (selectedFolderPath ? `${selectedFolderPath}\\upscaled_${scale}x` : "")
              }
              onOpenFolder={() => {
                const target =
                  customOutputDir ||
                  (selectedFolderPath ? `${selectedFolderPath}\\upscaled_${scale}x` : "");
                if (target) invoke("show_in_folder", { filePath: target });
              }}
            />
          ) : upscaledDataUrl && originalDataUrl && upscaledResult ? (
            <ImageComparator
              originalSrc={originalDataUrl}
              upscaledSrc={upscaledDataUrl}
              originalFileName={
                selectedFilePath
                  ? selectedFilePath.split(/[\\/]/).pop() || "Imagen"
                  : "Imagen"
              }
              outputPath={upscaledResult.outputPath}
              durationSecs={upscaledResult.durationSecs}
              scale={scale}
              modelName={activeModelObj.name}
              onReset={() => {
                setSelectedFilePath(null);
                setOriginalDataUrl(null);
                setUpscaledDataUrl(null);
                setUpscaledResult(null);
              }}
            />
          ) : (
            <DropZone
              onSelectFile={handleSelectFile}
              isDraggingOver={isDraggingOver}
            />
          )}
        </main>
      </div>

      <SettingsModal
        isOpen={isSettingsOpen}
        onClose={() => setIsSettingsOpen(false)}
        serverUrl={serverUrl}
        onSaveServerUrl={handleSaveServerUrl}
        apiToken={apiToken}
        onSaveApiToken={handleSaveApiToken}
        serverHealth={serverHealth}
        onRefreshHealth={refreshHealth}
      />
    </div>
  );
};
