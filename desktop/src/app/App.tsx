import React, { useState, useEffect, useCallback, useRef } from "react";
import { Header } from "../components/Header";
import { Sidebar } from "../components/Sidebar";
import { DropZone } from "../components/DropZone";
import { ImageComparator } from "../components/ImageComparator";
import { BatchView } from "../components/BatchView";
import { SettingsModal, SettingsTab } from "../components/SettingsModal";
import { AboutModal } from "../components/AboutModal";
import { UpdateModal } from "../components/UpdateModal";
import {
  applyThemePreference,
  getSavedThemePreference,
  subscribeSystemTheme,
} from "../services/theme";
import {
  AIModel,
  BatchItem,
  ServerHealth,
  UpdateRelease,
  APP_VERSION,
} from "../services/types";
import {
  checkServerHealth,
  checkLocalEngine,
  DEFAULT_MODELS,
  syncModelsWithLocalEngine,
  DLSS_NR_MODEL,
  RTX_VIDEO_MODEL,
  upscaleFile,
} from "../services/api";
import { checkForUpdates } from "../services/updater";
import { open } from "@tauri-apps/plugin-dialog";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { type UnlistenFn } from "@tauri-apps/api/event";
import { UploadCloud, AlertCircle } from "lucide-react";
import "./App.css";

export const App: React.FC = () => {
  // Configuración del servidor (Por defecto localhost:8085 para local, o configurable para remoto)
  const [serverUrl, setServerUrl] = useState<string>(() => {
    return localStorage.getItem("prisma_upscaler_url") || "http://localhost:8085";
  });
  const [apiToken, setApiToken] = useState<string>(() => {
    return localStorage.getItem("prisma_upscaler_token") || "";
  });
  const [serverHealth, setServerHealth] = useState<ServerHealth | null>(null);
  const [models, setModels] = useState<AIModel[]>(DEFAULT_MODELS);
  const [selectedModel, setSelectedModel] = useState<string>("realesrgan-x4plus-anime");
  const [scale, setScale] = useState<1 | 2 | 3 | 4>(4);

  useEffect(() => {
    const model = models.find((m) => m.id === selectedModel);
    if (model && !model.scales.includes(scale)) {
      setScale(model.scales[0] as 1 | 2 | 3 | 4);
    }
  }, [models, selectedModel, scale]);

  // Estados de auto-actualización (Ecosistema Core)
  const [availableUpdate, setAvailableUpdate] = useState<UpdateRelease | null>(null);
  const [showUpdateModal, setShowUpdateModal] = useState<boolean>(false);
  const [isCheckingUpdate, setIsCheckingUpdate] = useState<boolean>(false);
  const [updateToast, setUpdateToast] = useState<string | null>(null);

  // Estado de procesamiento y modo
  const [isBatchMode, setIsBatchMode] = useState<boolean>(false);
  const [isProcessing, setIsProcessing] = useState<boolean>(false);

  // Modo individual
  const [selectedFilePath, setSelectedFilePath] = useState<string | null>(null);
  const [originalDataUrl, setOriginalDataUrl] = useState<string | null>(null);
  const [imageDimensions, setImageDimensions] = useState<{
    width: number;
    height: number;
  } | null>(null);
  const [upscaledDataUrl, setUpscaledDataUrl] = useState<string | null>(null);
  const [upscaledResult, setUpscaledResult] = useState<{
    outputPath: string;
    durationSecs: number;
  } | null>(null);

  // Modo lotes
  const [selectedFolderPath, setSelectedFolderPath] = useState<string | null>(null);
  const [batchItems, setBatchItems] = useState<BatchItem[]>([]);

  // Guard de debounce y deduplicación contra eventos concurrentes de drop
  const lastDropTimeRef = useRef<number>(0);
  const lastDroppedSigRef = useRef<string>("");
  const previewRequestRef = useRef(0);

  // Estado de carga de imagen pesada
  const [loadingImageName, setLoadingImageName] = useState<string | null>(null);

  // Cálculo automático de dimensiones de la imagen cargada
  useEffect(() => {
    if (!originalDataUrl) {
      setImageDimensions(null);
      return;
    }
    const img = new Image();
    img.onload = () => {
      setImageDimensions({ width: img.naturalWidth, height: img.naturalHeight });
      setLoadingImageName(null);
    };
    img.onerror = () => {
      setImageDimensions(null);
      setOriginalDataUrl(null);
      setSelectedFilePath(null);
      setLoadingImageName(null);
      setErrorMessage("El visor no pudo mostrar esta imagen. Prueba una copia convertida a PNG.");
    };
    img.src = originalDataUrl;
    return () => { img.onload = null; img.onerror = null; };
  }, [originalDataUrl]);

  // Directorio de salida personalizado
  const [customOutputDir, setCustomOutputDir] = useState<string | null>(null);

  // Modales
  const [isSettingsOpen, setIsSettingsOpen] = useState<boolean>(false);
  const [settingsInitialTab, setSettingsInitialTab] = useState<SettingsTab>("preferences");
  const [isAboutOpen, setIsAboutOpen] = useState<boolean>(false);
  const [isDraggingOver, setIsDraggingOver] = useState<boolean>(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  useEffect(() => {
    const sync = () => applyThemePreference(getSavedThemePreference());
    sync();
    return subscribeSystemTheme(sync);
  }, []);

  const openSettingsTab = useCallback((tab: SettingsTab) => {
    setSettingsInitialTab(tab);
    setIsSettingsOpen(true);
  }, []);

  // 1. Salud del servidor al arrancar y periódica
  const refreshHealth = useCallback(async (urlToTest?: string) => {
    const health = await checkServerHealth(urlToTest || serverUrl);
    setServerHealth(health);
    try {
      const local = health.is_local_engine ? await checkLocalEngine() : null;
      const nextModels = [...syncModelsWithLocalEngine(DEFAULT_MODELS, health.is_local_engine && local?.installed ? local : null)];
      // Estas rutas dependen de un runtime externo; no forman parte del catálogo base.
      for (const model of [RTX_VIDEO_MODEL, DLSS_NR_MODEL]) {
        if (health.engines?.some((engine) => engine.id === model.id && engine.available)) {
          nextModels.push(model);
        }
      }
      if (nextModels.length === 0) return;
      setModels(nextModels);
      setSelectedModel((current) => nextModels.some((m) => m.id === current) ? current : nextModels[0].id);
    } catch {
      // Entorno no Tauri o inicialización silenciosa
    }
  }, [serverUrl]);

  useEffect(() => {
    refreshHealth();
    const interval = setInterval(() => {
      refreshHealth();
    }, 15000);
    return () => clearInterval(interval);
  }, [refreshHealth]);

  // Sincronizar título de ventana nativa con indicador DEV en desarrollo
  useEffect(() => {
    const isDev = import.meta.env.DEV;
    const title = isDev
      ? "Prisma Upscaler DEV · Super-Resolución por IA"
      : "Prisma Upscaler · Super-Resolución por IA";
    document.title = title;
    import("@tauri-apps/api/window")
      .then(({ getCurrentWindow }) => {
        getCurrentWindow().setTitle(title).catch(() => {});
      })
      .catch(() => {});
  }, []);

  // 2. Comprobación de actualizaciones (Docs/features/auto-updater)
  useEffect(() => {
    // Comprobación silenciosa al inicio
    const checkSilent = async () => {
      try {
        const update = await checkForUpdates();
        if (update) {
          setAvailableUpdate(update);
          setShowUpdateModal(true);
        }
      } catch (err) {
        console.warn("Comprobación silenciosa de actualización omitida:", err);
      }
    };
    checkSilent();
  }, []);

  const handleManualCheckUpdates = async (): Promise<
    "available" | "up-to-date" | "error"
  > => {
    setIsCheckingUpdate(true);
    try {
      const update = await checkForUpdates();
      if (update) {
        setAvailableUpdate(update);
        setShowUpdateModal(true);
        return "available";
      } else {
        // Notificación Toast flotante centrada superior durante 4 segundos
        setUpdateToast(`✅ ¡Estás en la última versión oficial (v${APP_VERSION})!`);
        setTimeout(() => {
          setUpdateToast(null);
        }, 4000);
        return "up-to-date";
      }
    } catch (err) {
      setUpdateToast("⚠️ No se pudo comprobar actualizaciones en este momento");
      setTimeout(() => {
        setUpdateToast(null);
      }, 4000);
      return "error";
    } finally {
      setIsCheckingUpdate(false);
    }
  };

  // 3. Handlers de configuración
  const handleSaveServerUrl = (url: string) => {
    setServerUrl(url);
    localStorage.setItem("prisma_upscaler_url", url);
    refreshHealth(url);
  };

  const handleSaveApiToken = (token: string) => {
    setApiToken(token);
    localStorage.setItem("prisma_upscaler_token", token);
  };

  // 4. Cargar archivo para vista previa individual
  const loadFileForPreview = useCallback(async (filePath: string) => {
    const requestId = ++previewRequestRef.current;
    const fileName = filePath.split(/[\\/]/).pop() || "imagen";
    setLoadingImageName(fileName);
    setOriginalDataUrl(null);
    setImageDimensions(null);
    setErrorMessage(null);
    setSelectedFilePath(null);
    setUpscaledResult(null);
    setUpscaledDataUrl(null);
    try {
      const dataUrl: string = await invoke("read_image_data_url", { filePath });
      if (requestId !== previewRequestRef.current) return;
      setSelectedFilePath(filePath);
      setOriginalDataUrl(dataUrl);
    } catch (err) {
      if (requestId !== previewRequestRef.current) return;
      console.error("Error cargando vista previa de imagen:", err);
      setLoadingImageName(null);
      setSelectedFilePath(null);
      setErrorMessage(`No se pudo abrir la imagen: ${String(err)}`);
    }
  }, []);

  // 4.1 Carga automática por Deep Link o argumentos CLI (Aurora Synapse / Explorer)
  useEffect(() => {
    const checkLaunchArgs = async () => {
      try {
        const initialPath: string | null = await invoke("get_launch_args");
        if (initialPath) {
          loadFileForPreview(initialPath);
        }
      } catch (err) {
        console.warn("No se encontraron argumentos de lanzamiento iniciales:", err);
      }
    };
    checkLaunchArgs();
  }, [loadFileForPreview]);

  // 5. Seleccionar archivo individual mediante diálogo
  const handleSelectFile = async () => {
    try {
      const selected = await open({
        multiple: false,
        filters: [
          {
            name: "Imágenes",
            extensions: ["png", "jpg", "jpeg", "webp", "heic", "heif", "avif"],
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

  // 6. Seleccionar carpeta para aumento por lotes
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

  // 7. Seleccionar directorio de salida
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

  // 8. Copiar imagen activa al portapapeles (Ctrl+C / Botón de barra)
  const handleCopyActiveImage = useCallback(async () => {
    const targetUrl = upscaledDataUrl || originalDataUrl;
    if (!targetUrl) return;

    try {
      const img = new Image();
      img.crossOrigin = "anonymous";
      img.src = targetUrl;
      await new Promise((resolve, reject) => {
        img.onload = resolve;
        img.onerror = reject;
      });

      const canvas = document.createElement("canvas");
      canvas.width = img.naturalWidth;
      canvas.height = img.naturalHeight;
      const ctx = canvas.getContext("2d");
      if (!ctx) throw new Error("No se pudo obtener el contexto 2D del canvas");
      ctx.drawImage(img, 0, 0);

      const blob = await new Promise<Blob | null>((resolve) =>
        canvas.toBlob(resolve, "image/png")
      );
      if (!blob) throw new Error("No se pudo generar el blob PNG");

      await navigator.clipboard.write([
        new ClipboardItem({ "image/png": blob }),
      ]);

      const label = upscaledDataUrl ? "Imagen escalada" : "Imagen original";
      setUpdateToast(`📋 ¡${label} copiada al portapapeles!`);
      setTimeout(() => {
        setUpdateToast((curr) => (curr?.startsWith("📋") ? null : curr));
      }, 3000);
    } catch (err: any) {
      console.error("Error copiando imagen al portapapeles:", err);
      const msg = err?.message || (typeof err === "string" ? err : "Error al copiar");
      setUpdateToast(`⚠️ No se pudo copiar: ${msg}`);
      setTimeout(() => {
        setUpdateToast((curr) => (curr?.startsWith("⚠️") ? null : curr));
      }, 3500);
    }
  }, [upscaledDataUrl, originalDataUrl]);

  // Listener global para atajo Ctrl+C / Cmd+C
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && (e.key === "c" || e.key === "C")) {
        const tag = (e.target as HTMLElement)?.tagName?.toLowerCase();
        if (tag === "input" || tag === "textarea") return;
        if (upscaledDataUrl || originalDataUrl) {
          e.preventDefault();
          void handleCopyActiveImage();
        }
      }
    };
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [upscaledDataUrl, originalDataUrl, handleCopyActiveImage]);

  // 8.1 Pegar imagen desde portapapeles con Ctrl+V
  useEffect(() => {
    const handlePaste = async (e: ClipboardEvent) => {
      const items = e.clipboardData?.items;
      if (!items) return;

      for (let i = 0; i < items.length; i++) {
        if (items[i].type.startsWith("image/")) {
          const file = items[i].getAsFile();
          if (file) {
            const reader = new FileReader();
            reader.onload = async () => {
              const dataUrl = reader.result as string;
              setOriginalDataUrl(dataUrl);
              setUpscaledResult(null);
              setUpscaledDataUrl(null);
              try {
                const diskPath: string = await invoke("save_clipboard_image", { dataUrl });
                setSelectedFilePath(diskPath);
                setUpdateToast("📋 Imagen pegada desde el portapapeles");
                setTimeout(() => {
                  setUpdateToast((curr) => (curr?.startsWith("📋") ? null : curr));
                }, 3000);
              } catch (err) {
                console.error("Error guardando imagen del portapapeles:", err);
                setSelectedFilePath("Imagen_del_Portapapeles.png");
              }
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

  // 9. Procesamiento unificado de rutas arrastradas (Archivos individuales, múltiples o carpetas)
  const handleDroppedPaths = useCallback(
    async (paths: string[]) => {
      setIsDraggingOver(false);
      if (!paths || paths.length === 0) return;

      // Normalizar rutas y calcular firma única del evento
      const normalize = (p: string) => p.trim().replace(/\\/g, "/").toLowerCase();
      const sig = paths.map(normalize).sort().join("|");
      const now = Date.now();

      // Si el mismo evento de drop llega por un canal paralelo dentro de los últimos 600ms, descartar duplicado
      if (now - lastDropTimeRef.current < 600 && sig === lastDroppedSigRef.current) {
        return;
      }
      lastDropTimeRef.current = now;
      lastDroppedSigRef.current = sig;

      const imageExtensions = [".png", ".jpg", ".jpeg", ".webp", ".bmp", ".heic", ".heif", ".avif"];
      const isImage = (p: string) =>
        imageExtensions.some((ext) => p.toLowerCase().endsWith(ext));

      // Caso A: Si es una sola ruta y es un directorio
      if (paths.length === 1) {
        const candidate = paths[0];
        try {
          const images: string[] = await invoke("list_images_in_dir", {
            dirPath: candidate,
          });
          if (images && images.length > 0) {
            setIsBatchMode(true);
            setSelectedFolderPath(candidate);
            const items: BatchItem[] = images.map((p, idx) => ({
              id: `dir-${Date.now()}-${idx}-${p}`,
              filePath: p,
              fileName: p.split(/[\\/]/).pop() || "imagen",
              status: "pending",
            }));
            setBatchItems(items);
            return;
          }
        } catch {
          // No era directorio o falló la lectura, continuar como archivo común
        }
      }

      // Caso B: Filtrar rutas con extensiones de imagen admitidas y deduplicar en el lote entrante
      const uniqueIncoming: string[] = [];
      const seenSet = new Set<string>();
      for (const p of paths) {
        if (isImage(p)) {
          const norm = normalize(p);
          if (!seenSet.has(norm)) {
            seenSet.add(norm);
            uniqueIncoming.push(p);
          }
        }
      }

      if (uniqueIncoming.length === 0) return;

      if (uniqueIncoming.length === 1 && !isBatchMode) {
        // Modo individual: cargar directamente en la vista previa
        await loadFileForPreview(uniqueIncoming[0]);
      } else {
        // Múltiples imágenes o modo lote activo: incorporar a la cola evitando duplicados existentes
        setIsBatchMode(true);
        setBatchItems((prev) => {
          const existingSet = new Set(prev.map((it) => normalize(it.filePath)));
          const toAdd: BatchItem[] = [];
          for (const p of uniqueIncoming) {
            const norm = normalize(p);
            if (!existingSet.has(norm)) {
              existingSet.add(norm);
              toAdd.push({
                id: `batch-${Date.now()}-${Math.random().toString(36).slice(2, 7)}-${p}`,
                filePath: p,
                fileName: p.split(/[\\/]/).pop() || "imagen",
                status: "pending",
              });
            }
          }
          return [...prev, ...toAdd];
        });
      }
    },
    [isBatchMode, loadFileForPreview]
  );

  // Fallback de recepción para Drag & Drop directo por HTML5 / FileList
  const handleDropFiles = useCallback(
    async (fileList: FileList) => {
      setIsDraggingOver(false);
      if (!fileList || fileList.length === 0) return;

      const nativePaths: string[] = [];
      for (let i = 0; i < fileList.length; i++) {
        const p = (fileList[i] as any).path;
        if (p && typeof p === "string") {
          nativePaths.push(p);
        }
      }

      if (nativePaths.length > 0) {
        void handleDroppedPaths(nativePaths);
        return;
      }

      const first = fileList[0];
      if (
        first.type.startsWith("image/") ||
        /\.(png|jpe?g|webp|bmp|hei[cf]|avif)$/i.test(first.name)
      ) {
        const reader = new FileReader();
        reader.onload = async () => {
          const dataUrl = reader.result as string;
          setOriginalDataUrl(dataUrl);
          setUpscaledResult(null);
          setUpscaledDataUrl(null);
          try {
            const diskPath: string = await invoke("save_clipboard_image", { dataUrl });
            setSelectedFilePath(diskPath);
          } catch {
            setSelectedFilePath(first.name);
          }
        };
        reader.readAsDataURL(first);
      }
    },
    [handleDroppedPaths]
  );

  // 10. Listeners globales de Drag & Drop (Nativo Tauri v2 + prevención de cursor 🚫 en Windows)
  useEffect(() => {
    // Fase de captura en window y document para garantizar dropEffect = "copy" (evita cursor 🚫)
    const handleDragEnterCapture = (e: DragEvent) => {
      e.preventDefault();
      if (e.dataTransfer) {
        e.dataTransfer.dropEffect = "copy";
      }
      setIsDraggingOver(true);
    };

    const handleDragOverCapture = (e: DragEvent) => {
      e.preventDefault();
      if (e.dataTransfer) {
        e.dataTransfer.dropEffect = "copy";
      }
      setIsDraggingOver(true);
    };

    const handleDragLeaveCapture = (e: DragEvent) => {
      if (!e.relatedTarget || e.relatedTarget === document.documentElement) {
        setIsDraggingOver(false);
      }
    };

    const handleWindowDropCapture = (e: DragEvent) => {
      e.preventDefault();
      setIsDraggingOver(false);
      if (e.dataTransfer?.files && e.dataTransfer.files.length > 0) {
        const files = e.dataTransfer.files;
        const nativePaths: string[] = [];
        for (let i = 0; i < files.length; i++) {
          const p = (files[i] as any).path;
          if (p && typeof p === "string") {
            nativePaths.push(p);
          }
        }

        if (nativePaths.length > 0) {
          void handleDroppedPaths(nativePaths);
          return;
        }

        const first = files[0];
        if (
          first.type.startsWith("image/") ||
          /\.(png|jpe?g|webp|bmp|hei[cf]|avif)$/i.test(first.name)
        ) {
          const reader = new FileReader();
          reader.onload = async () => {
            const dataUrl = reader.result as string;
            setOriginalDataUrl(dataUrl);
            setUpscaledResult(null);
            setUpscaledDataUrl(null);
            try {
              const diskPath: string = await invoke("save_clipboard_image", { dataUrl });
              setSelectedFilePath(diskPath);
            } catch {
              setSelectedFilePath(first.name);
            }
          };
          reader.readAsDataURL(first);
        }
      }
    };

    window.addEventListener("dragenter", handleDragEnterCapture, true);
    window.addEventListener("dragover", handleDragOverCapture, true);
    window.addEventListener("dragleave", handleDragLeaveCapture, true);
    window.addEventListener("drop", handleWindowDropCapture, true);
    document.addEventListener("dragenter", handleDragEnterCapture, true);
    document.addEventListener("dragover", handleDragOverCapture, true);
    document.addEventListener("dragleave", handleDragLeaveCapture, true);
    document.addEventListener("drop", handleWindowDropCapture, true);

    const unlistens: UnlistenFn[] = [];
    let isCancelled = false;

    // API nativa Webview de Tauri v2 (getCurrentWebview().onDragDropEvent) - Seguro y sin colisión OLE

    // 2. API nativa Webview de Tauri v2 (getCurrentWebview().onDragDropEvent)
    try {
      const webview = getCurrentWebview();
      webview
        .onDragDropEvent((event) => {
          if (isCancelled) return;
          if (event.payload.type === "over" || event.payload.type === "enter") {
            setIsDraggingOver(true);
          } else if (event.payload.type === "drop") {
            setIsDraggingOver(false);
            if (event.payload.paths && event.payload.paths.length > 0) {
              void handleDroppedPaths(event.payload.paths);
            }
          } else {
            setIsDraggingOver(false);
          }
        })
        .then((u) => {
          if (isCancelled) u();
          else unlistens.push(u);
        })
        .catch(() => {});
    } catch (err) {
      console.warn("No se pudo registrar listener onDragDropEvent en Webview:", err);
    }

    return () => {
      isCancelled = true;
      window.removeEventListener("dragenter", handleDragEnterCapture, true);
      window.removeEventListener("dragover", handleDragOverCapture, true);
      window.removeEventListener("dragleave", handleDragLeaveCapture, true);
      window.removeEventListener("drop", handleWindowDropCapture, true);
      document.removeEventListener("dragenter", handleDragEnterCapture, true);
      document.removeEventListener("dragover", handleDragOverCapture, true);
      document.removeEventListener("dragleave", handleDragLeaveCapture, true);
      document.removeEventListener("drop", handleWindowDropCapture, true);
      for (const u of unlistens) {
        try {
          u();
        } catch {}
      }
    };
  }, [handleDroppedPaths]);

  // 11. Iniciar proceso de escalado (Individual o Lote)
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
          const res = await upscaleFile(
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
          const msg = err?.message || (typeof err === "string" ? err : JSON.stringify(err));
          updated[i] = {
            ...updated[i],
            status: "error",
            errorMessage: msg || "Error",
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
        const res = await upscaleFile(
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
        const msg = err?.message || (typeof err === "string" ? err : JSON.stringify(err));
        setErrorMessage(msg);
      } finally {
        setIsProcessing(false);
      }
    }
  };

  const activeModelObj = models.find((m) => m.id === selectedModel) || models[0];

  return (
    <div className="app-container">
      {/* Toast Flotante Superior (Core Docs: centrado superior, 4 segundos) */}
      {updateToast && (
        <div className="floating-update-toast animate-slide-down" role="status">
          <span>{updateToast}</span>
        </div>
      )}

      {/* Overlay global cuando se arrastra un archivo o carpeta sobre cualquier vista */}
      {isDraggingOver && (
        <div className="global-drag-overlay animate-fade-in">
          <div className="global-drag-card">
            <UploadCloud size={56} className="global-drag-icon" />
            <h3>Suelta tu imagen o carpeta aquí</h3>
            <p>Se procesará automáticamente con super-resolución de IA</p>
          </div>
        </div>
      )}

      <Header
        serverHealth={serverHealth}
        serverUrl={serverUrl}
        onOpenSettings={() => openSettingsTab("preferences")}
        onOpenEngineConfig={() => openSettingsTab("config")}
        onOpenAbout={() => setIsAboutOpen(true)}
        onCheckUpdates={handleManualCheckUpdates}
        isCheckingUpdate={isCheckingUpdate}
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
          imageDimensions={imageDimensions}
          onOpenSettings={() => openSettingsTab("config")}
        />

        <main className="viewport-container">
          {isBatchMode ? (
            <BatchView
              folderPath={selectedFolderPath || "Lote de imágenes"}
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
              onClearBatch={() => {
                setBatchItems([]);
                setSelectedFolderPath(null);
              }}
              onRemoveItem={(id) => {
                setBatchItems((prev) => prev.filter((item) => item.id !== id));
              }}
            />
          ) : loadingImageName ? (
            <div className="image-loading-state animate-fade-in">
              <div className="image-loading-card">
                <div className="image-loading-spinner">
                  <div className="image-loading-ring" />
                  <div className="image-loading-core" />
                </div>
                <div className="image-loading-text">
                  <strong>Cargando imagen…</strong>
                  <span title={loadingImageName}>{loadingImageName}</span>
                </div>
                <p className="image-loading-hint">
                  Preparando vista previa de alta resolución
                </p>
              </div>
            </div>
          ) : originalDataUrl ? (
            <ImageComparator
              originalSrc={originalDataUrl}
              upscaledSrc={upscaledDataUrl}
              originalFileName={
                selectedFilePath
                  ? selectedFilePath.split(/[\\/]/).pop() || "Imagen"
                  : "Imagen"
              }
              outputPath={upscaledResult?.outputPath}
              durationSecs={upscaledResult?.durationSecs}
              scale={scale}
              modelName={activeModelObj.name}
              dimensions={imageDimensions}
              onCopy={handleCopyActiveImage}
              onSelectFile={handleSelectFile}
              onReset={() => {
                previewRequestRef.current += 1;
                setSelectedFilePath(null);
                setOriginalDataUrl(null);
                setUpscaledDataUrl(null);
                setUpscaledResult(null);
                setImageDimensions(null);
              }}
            />
          ) : (
            <DropZone
              onSelectFile={handleSelectFile}
              isDraggingOver={isDraggingOver}
              onDropFiles={handleDropFiles}
              isLocalEngine={serverHealth?.is_local_engine}
            />
          )}
        </main>
      </div>

      <SettingsModal
        isProcessing={isProcessing}
        isOpen={isSettingsOpen}
        initialTab={settingsInitialTab}
        onClose={() => setIsSettingsOpen(false)}
        serverUrl={serverUrl}
        onSaveServerUrl={handleSaveServerUrl}
        apiToken={apiToken}
        onSaveApiToken={handleSaveApiToken}
        serverHealth={serverHealth}
        onRefreshHealth={refreshHealth}
      />

      <AboutModal
        isOpen={isAboutOpen}
        onClose={() => setIsAboutOpen(false)}
        onCheckUpdates={handleManualCheckUpdates}
        isCheckingUpdate={isCheckingUpdate}
      />

      {/* Modal Central Interactivo de Actualización (80% ancho, máx. 480px) */}
      <UpdateModal
        isOpen={showUpdateModal}
        onClose={() => setShowUpdateModal(false)}
        release={availableUpdate}
      />

      {/* Modal de Error Moderno (sin bloquear el hilo de Win32/WebView2) */}
      {errorMessage && (
        <div className="modal-backdrop animate-fade-in" onClick={() => setErrorMessage(null)}>
          <div
            className="modal-card animate-scale-up"
            onClick={(e) => e.stopPropagation()}
            style={{ maxWidth: 520 }}
          >
            <div className="modal-header">
              <div style={{ display: "flex", alignItems: "center", gap: 10 }}>
                <AlertCircle size={22} color="#f43f5e" />
                <h3 style={{ margin: 0, fontSize: "1.15rem" }}>Error durante el escalado</h3>
              </div>
              <button className="modal-close-btn" onClick={() => setErrorMessage(null)}>
                ✕
              </button>
            </div>
            <div
              className="modal-body"
              style={{ color: "var(--text-secondary)", fontSize: "0.92rem", lineHeight: 1.55 }}
            >
              <p style={{ margin: 0, wordBreak: "break-word" }}>{errorMessage}</p>
            </div>
            <div className="modal-footer" style={{ justifyContent: "flex-end" }}>
              <button className="btn-primary" onClick={() => setErrorMessage(null)}>
                Entendido
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
