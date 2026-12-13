#[derive(Debug)]
pub enum DownloadEvent {
    Started { filename: String, path: std::path::PathBuf },
    Finished { filename: String, path: Option<std::path::PathBuf>, success: bool },
    Rejected { filename: String, reason: String },
}

#[cfg(target_os = "windows")]
mod windows_browser {
    use super::DownloadEvent;
    use raw_window_handle::{
        HandleError, HasWindowHandle, RawWindowHandle, Win32WindowHandle, WindowHandle,
    };
    use std::num::NonZeroIsize;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex, mpsc};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use wry::{dpi::{LogicalPosition, LogicalSize}, Rect, WebView, WebViewBuilder};

    struct ParentWindow(NonZeroIsize);

    // The HWND belongs to the eframe root window and remains alive while the App owns this view.
    impl HasWindowHandle for ParentWindow {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let handle = Win32WindowHandle::new(self.0);
            let raw = RawWindowHandle::Win32(handle);
            // SAFETY: the stored HWND is a live eframe window handle for the duration of this call.
            Ok(unsafe { WindowHandle::borrow_raw(raw) })
        }
    }

    pub fn bounds(rect: eframe::egui::Rect) -> Rect {
        Rect {
            position: LogicalPosition::new(rect.min.x as f64, rect.min.y as f64).into(),
            size: LogicalSize::new(rect.width().max(1.0) as f64, rect.height().max(1.0) as f64).into(),
        }
    }

    fn safe_jar_filename(path: &Path) -> Option<String> {
        let proposed = path.file_name()?.to_str()?;
        if !proposed.to_ascii_lowercase().ends_with(".jar") { return None; }
        let safe: String = proposed.chars()
            .map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ' ' | '(' | ')') { c } else { '_' })
            .collect();
        (!safe.is_empty() && safe.to_ascii_lowercase().ends_with(".jar")).then_some(safe)
    }

    fn unique_destination(directory: &Path, filename: &str) -> PathBuf {
        let original = directory.join(filename);
        if !original.exists() { return original; }
        let path = Path::new(filename);
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("mod");
        let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("jar");
        for number in 2u64.. {
            let candidate = directory.join(format!("{} ({}).{}", stem, number, extension));
            if !candidate.exists() { return candidate; }
        }
        unreachable!("u64 download suffixes exhausted")
    }

    pub fn create(
        url: &str,
        bounds: Rect,
        download_dir: Arc<Mutex<PathBuf>>,
        webview_data_dir: PathBuf,
    ) -> Result<(WebView, wry::WebContext, mpsc::Receiver<DownloadEvent>), String> {
        let hwnd = unsafe { GetActiveWindow() };
        let hwnd = NonZeroIsize::new(hwnd as isize)
            .ok_or_else(|| "Could not get the Minecraft Server Studio window handle.".to_string())?;
        let parent = ParentWindow(hwnd);
        std::fs::create_dir_all(&webview_data_dir)
            .map_err(|error| format!("Could not create the WebView2 profile folder: {error}"))?;
        let mut web_context = wry::WebContext::new(Some(webview_data_dir));
        let (download_tx, download_rx) = mpsc::channel();
        let start_tx = download_tx.clone();
        let complete_tx = download_tx;

        let webview = WebViewBuilder::new_with_web_context(&mut web_context)
            .with_url(url)
            .with_bounds(bounds)
            .with_download_started_handler(move |_url, suggested_path| {
                let original_name = suggested_path.file_name()
                    .and_then(|name| name.to_str())
                    .unwrap_or("download");
                let Some(filename) = safe_jar_filename(suggested_path) else {
                    let _ = start_tx.send(DownloadEvent::Rejected {
                        filename: original_name.to_string(),
                        reason: "Only server mod .jar downloads are accepted here. Resource packs, shader packs, client-only mods, and .mrpack files are not server mods.".into(),
                    });
                    return false;
                };

                let directory = match download_dir.lock() {
                    Ok(path) => path.clone(),
                    Err(_) => {
                        let _ = start_tx.send(DownloadEvent::Rejected {
                            filename,
                            reason: "Could not access the selected server's mods folder.".into(),
                        });
                        return false;
                    }
                };
                if !directory.is_absolute() {
                    let _ = start_tx.send(DownloadEvent::Rejected {
                        filename,
                        reason: "The selected server's mods folder is not an absolute path.".into(),
                    });
                    return false;
                }
                if let Err(error) = std::fs::create_dir_all(&directory) {
                    let _ = start_tx.send(DownloadEvent::Rejected {
                        filename,
                        reason: format!("Could not create the mods folder: {}", error),
                    });
                    return false;
                }

                *suggested_path = unique_destination(&directory, &filename);
                let _ = start_tx.send(DownloadEvent::Started {
                    filename,
                    path: suggested_path.clone(),
                });
                true
            })
            .with_download_completed_handler(move |_url, path, success| {
                let filename = path.as_deref()
                    .and_then(|path| path.file_name())
                    .and_then(|name| name.to_str())
                    .unwrap_or("mod download")
                    .to_string();
                let _ = complete_tx.send(DownloadEvent::Finished { filename, path, success });
            })
            .build_as_child(&parent)
            .map_err(|error| format!("Could not create the Modrinth browser: {error}"))?;

        Ok((webview, web_context, download_rx))
    }
}

#[cfg(target_os = "windows")]
pub use windows_browser::{bounds, create};
