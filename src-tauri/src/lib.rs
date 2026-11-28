use std::io::Cursor;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

const APP_URL: &str = "https://perchance.org/corex-aria-img";

const INITIALIZATION_SCRIPT: &str = r##"
(() => {
    const selectors = [
        "#adCtn",
        "#menuBarEl",
        "#perchance-error-indicator",
        "#minimalModeMenuBtn",
        "#perchanceConsoleEl",
        "#mainModelTextEditorCtn",
        "#mainOutputTemplateEditorCtn",
        "#main .gutter.gutter-vertical"
    ];

    const removeUnwantedElements = () => {
        for (const selector of selectors) {
            document.querySelectorAll(selector).forEach(element => element.remove());
        }
    };

    const startCleanup = () => {
        removeUnwantedElements();
        const observer = new MutationObserver(removeUnwantedElements);
        observer.observe(document.documentElement, { childList: true, subtree: true });
    };

    if (document.documentElement) {
        startCleanup();
    } else {
        document.addEventListener("DOMContentLoaded", startCleanup, { once: true });
    }

    document.addEventListener("keydown", event => {
        const refreshKey = event.key.toLowerCase() === "r" && (event.ctrlKey || event.metaKey);
        if (refreshKey || event.key === "F5") {
            event.preventDefault();
            event.stopImmediatePropagation();
            if (event.shiftKey) {
                const currentUrl = new URL(window.location.href);
                currentUrl.searchParams.set("_corex_refresh", Date.now().toString());
                window.location.replace(currentUrl.toString());
            } else {
                window.location.reload();
            }
        }
    }, true);

    document.addEventListener("click", event => {
        const link = event.target.closest("a[href]");
        if (!link) return;

        const destination = new URL(link.href, window.location.href);
        if (link.target === "_blank" || destination.origin !== window.location.origin) {
            event.preventDefault();
            event.stopPropagation();
            window.__TAURI__.core.invoke("open_external", { url: destination.href });
        }
    }, true);

    window.open = (url) => {
        if (url) {
            window.__TAURI__.core.invoke("open_external", {
                url: new URL(url, window.location.href).href
            });
        }
        return null;
    };
})();
"##;

#[tauri::command]
fn open_external(url: String) -> Result<(), String> {
    let parsed = url::Url::parse(&url).map_err(|error| error.to_string())?;
    match parsed.scheme() {
        "http" | "https" | "mailto" => {}
        _ => return Err("Type de lien externe non autorisé".into()),
    }
    open::that(parsed.as_str()).map_err(|error| error.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .invoke_handler(tauri::generate_handler![open_external])
        .setup(|app| {
            let icon_file = include_bytes!("../../ressources/corex_aria.ico");
            let icon_directory = ico::IconDir::read(Cursor::new(icon_file.as_slice()))?;
            let icon_entry = icon_directory.entries().first().ok_or("Icône introuvable")?;
            let icon_image = icon_entry.decode()?;
            let icon = tauri::image::Image::new_owned(
                icon_image.rgba_data().to_vec(),
                icon_image.width(),
                icon_image.height(),
            );

            let url = APP_URL.parse().map_err(|error| {
                std::io::Error::new(std::io::ErrorKind::InvalidInput, error)
            })?;

            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Corex-Aria-img")
                .inner_size(1000.0, 700.0)
                .min_inner_size(700.0, 550.0)
                .resizable(true)
                .visible(true)
                .icon(icon)?
                .initialization_script(INITIALIZATION_SCRIPT)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Erreur lors du lancement de Corex-Aria-img");
}
