#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod capabilities;
mod commands;
mod db;
mod discovery;
mod keychain;
mod models;
mod proxy;

use crate::commands::AppRuntimeInfo;
use crate::keychain::SecretStore;
use crate::proxy::router::RouterState;
use crate::proxy::server::{build_router, ProxyContext};
use sqlx::SqlitePool;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicU16, Ordering};
use std::sync::Arc;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Emitter, Manager, RunEvent, WindowEvent,
};
use tokio::sync::RwLock;

/// Zero-Config Local Port Binding: tries 4040..=4050 automatically so the app never fails on port conflict.
async fn bind_first_available_port() -> (tokio::net::TcpListener, u16) {
    for port in 4040..=4050 {
        let addr = SocketAddr::from(([127, 0, 0, 1], port));
        if let Ok(listener) = tokio::net::TcpListener::bind(addr).await {
            return (listener, port);
        }
    }
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))
        .await
        .expect("Failed to bind any local port on 127.0.0.1");
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(4040);
    (listener, port)
}

fn main() {
    tracing_subscriber::fmt::init();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("Failed to resolve OS app data directory");
            let db_path = data_dir.join("router.db");

            let active_port = Arc::new(AtomicU16::new(4040));
            let shared_http = reqwest::Client::new();
            let secrets = Arc::new(SecretStore::new(data_dir, None));
            let router_state = Arc::new(RwLock::new(RouterState::default()));
            let db_pool: Arc<RwLock<Option<SqlitePool>>> = Arc::new(RwLock::new(None));
            let local_token = match secrets.get_secret("__local_proxy_token__") {
                Ok(tok) if !tok.trim().is_empty() => tok,
                _ => {
                    let generated = format!("lrk_{}", uuid::Uuid::new_v4().simple());
                    let _ = secrets.set_secret("__local_proxy_token__", &generated);
                    generated
                }
            };

            app.manage(AppRuntimeInfo {
                active_port: active_port.clone(),
                local_api_key: local_token.clone(),
                db_path_display: db_path.to_string_lossy().to_string(),
                http_client: shared_http.clone(),
                router_state: router_state.clone(),
                secrets: secrets.clone(),
                db_pool: db_pool.clone(),
            });

            let state_clone = router_state.clone();
            let secrets_clone = secrets.clone();
            let port_clone = active_port.clone();
            let pool_clone = db_pool.clone();

            tauri::async_runtime::spawn(async move {
                let pool = db::init_db(&db_path).await.expect("SQLite auto-init failed");

                // Hydrate live RouterState from SQLite on boot
                if let Ok((providers, keys, profiles)) = db::load_full_state(&pool).await {
                    let mut st = state_clone.write().await;
                    for p in providers {
                        st.providers.insert(p.id.clone(), p);
                    }
                    for k in keys {
                        st.api_keys.insert(k.id.clone(), k);
                    }
                    for prof in profiles {
                        st.profiles_by_slug.insert(prof.slug.clone(), prof);
                    }
                }
                if let Ok(aliases) = db::load_model_aliases(&pool).await {
                    let mut st = state_clone.write().await;
                    for a in aliases {
                        st.model_aliases.insert(a.alias, a.target_slug);
                    }
                }

                let prune_pool = pool.clone();
                {
                    let mut guard = pool_clone.write().await;
                    *guard = Some(pool);
                }

                // Periodic SQLite log retention (keeps latest 10,000 usage_ledger rows)
                tauri::async_runtime::spawn(async move {
                    let mut ticker = tokio::time::interval(std::time::Duration::from_secs(6 * 3600));
                    loop {
                        ticker.tick().await;
                        let _ = db::prune_old_logs(&prune_pool).await;
                    }
                });

                let ctx = Arc::new(ProxyContext {
                    router_state: state_clone,
                    secrets: secrets_clone,
                    local_bearer_token: local_token,
                    http_client: shared_http,
                    db_pool: pool_clone,
                });
                let router = build_router(ctx);
                let (listener, bound_port) = bind_first_available_port().await;
                port_clone.store(bound_port, Ordering::Relaxed);
                let _ = axum::serve(listener, router).await;
            });

            let open_item = MenuItem::with_id(app, "open", "فتح موجّه الذكاء المحلي", true, None::<&str>)?;
            let update_item = MenuItem::with_id(app, "check_updates", "التحقق من التحديثات", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "إيقاف البروكسي والخروج", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &update_item, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new().menu(&menu);
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        } else {
                            let _ = tauri::WebviewWindowBuilder::new(
                                app,
                                "main",
                                tauri::WebviewUrl::App("index.html".into()),
                            )
                            .title("موجّه الذكاء المحلي")
                            .inner_size(1240.0, 800.0)
                            .build();
                        }
                    }
                    "check_updates" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                            let _ = win.emit("tray-check-updates", ());
                        } else if let Ok(win) = tauri::WebviewWindowBuilder::new(
                            app,
                            "main",
                            tauri::WebviewUrl::App("index.html".into()),
                        )
                        .title("موجّه الذكاء المحلي")
                        .inner_size(1240.0, 800.0)
                        .build()
                        {
                            let _ = win.emit("tray-check-updates", ());
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_proxy_info,
            commands::verify_and_discover_models,
            commands::load_app_state,
            commands::upsert_provider,
            commands::delete_provider,
            commands::upsert_api_key,
            commands::delete_api_key,
            commands::upsert_routing_profile,
            commands::delete_routing_profile,
            commands::export_backup,
            commands::check_for_app_update,
            commands::install_app_update,
            commands::get_diagnostics_info,
            commands::get_autostart_enabled,
            commands::set_autostart_enabled,
            commands::get_usage_analytics,
            commands::query_ledger,
            commands::export_ledger_csv,
            commands::upsert_model_alias,
            commands::delete_model_alias,
            commands::decrypt_backup
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { .. } = event {
                let _ = window.destroy();
            }
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { code, api, .. } = event {
            // Only keep the app alive (in the tray) when the exit was requested by
            // closing the last window (code == None). An explicit exit — the tray's
            // "quit" item calling app.exit(0) — must be allowed through.
            if code.is_none() {
                api.prevent_exit();
            }
        }
    });
}
