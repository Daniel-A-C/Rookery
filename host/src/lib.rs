//! Rookery Core Desktop Host (Milestone 1).

pub mod app_actions;
pub mod commands;
pub mod hotkey;
pub mod monitors;
pub mod popover;
pub mod state;
pub mod tray;
pub mod webview_sandbox;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{Timelike, Utc};
use rookery_core::governor::PowerState;
use rookery_core::interaction::Interaction;
use rookery_core::manifest::ScheduleMode;
use rookery_core::orbital::{ORBITAL_STATE_FILE_NAME, OrbitalHavenState};
use rookery_core::settings::{SETTINGS_FILE_NAME, Settings};
use rookery_core::world::{WORLD_STATE_FILE_NAME, WorldState};
use rookery_platform::{DisplayInfo, desktop_layer, occlusion_probe, power_probe, screens_asleep};
use rookery_render::{
    AppCatalog, AudioEngine, CatalogState, FlightKeys, Gpu, RawPointer, Renderer,
};
use state::{HostInner, HostState};
use tauri::{AppHandle, Manager, RunEvent};

pub fn run() {
    let _ = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_millis()
        .try_init();

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            for arg in &args {
                if arg.starts_with("rookery://orbital/") {
                    let st = app.state::<HostState>();
                    if let Ok(new_orb) = OrbitalHavenState::from_share_string(arg) {
                        if let Ok(mut o) = st.catalog_state.orbital.lock() {
                            *o = new_orb;
                            let _ = o.save_atomic(&st.orbital_path);
                        }
                        let _ = st.switch_app(app, "orbital-haven");
                        st.emit_status_if_popover_open(app);
                    }
                } else if arg.starts_with("rookery://") {
                    let st = app.state::<HostState>();
                    if let Ok(new_world) = WorldState::from_share_string(arg) {
                        if let Ok(mut w) = st.world.lock() {
                            *w = new_world;
                            let _ = w.save_atomic(&st.world_path);
                        }
                        st.emit_status_if_popover_open(app);
                    }
                }
            }
            popover::open(app);
        }))
        .plugin(tauri_plugin_positioner::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .register_asynchronous_uri_scheme_protocol("rookery-app", |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            std::thread::spawn(move || {
                let response =
                    crate::webview_sandbox::handle_custom_protocol_with_app(Some(&app), &request);
                responder.respond(response);
            });
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::set_paused,
            commands::set_interactive,
            commands::get_settings,
            commands::update_settings,
            commands::set_hotkey_recording,
            commands::reset_hotkeys,
            commands::set_popover_blur,
            commands::start_drag,
            commands::get_catalog,
            commands::reload_catalog,
            commands::switch_app,
            commands::pan_forest,
            commands::execute_app_action,
            commands::plant_seed,
            commands::prune_branch,
            commands::feed_birds,
            commands::get_world_seed,
            commands::set_world_seed,
            commands::get_world_state_string,
            commands::import_world_string,
            commands::capture_snapshot,
            commands::record_loop,
            commands::record_video,
            commands::relaunch_app,
            commands::quit,
        ])
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let config_dir = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("rookery"));
            let settings_path = config_dir.join(SETTINGS_FILE_NAME);
            let (mut settings, outcome) = Settings::load(&settings_path);
            log::info!(
                "settings loaded from {} ({outcome:?})",
                settings_path.display()
            );

            let world_path = config_dir.join(WORLD_STATE_FILE_NAME);
            let mut world = WorldState::load_or_init(&world_path, 42);
            world.debug_mode = settings.debug_mode;
            let orbital_path = config_dir.join(ORBITAL_STATE_FILE_NAME);
            let orbital = OrbitalHavenState::load_or_init(&orbital_path, world.seed);

            let audio = AudioEngine::new(settings.audio, &settings.active_app);

            // Import any persisted controls from apps_state/*.json into settings if not present
            let apps_state_dir = config_dir.join("apps_state");
            if let Ok(entries) = std::fs::read_dir(&apps_state_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("json")
                        && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
                        && let Ok(bytes) = std::fs::read(&path)
                        && let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(&bytes)
                    {
                        let app_entry = settings.app_controls.entry(stem.to_string()).or_default();
                        for (k, v) in map {
                            app_entry.entry(k).or_insert_with(|| match v {
                                serde_json::Value::String(s) => s,
                                serde_json::Value::Number(n) => n.to_string(),
                                other => other.to_string(),
                            });
                        }
                    }
                }
            }

            let catalog_state = CatalogState::new(world.seed)
                .with_audio(audio.clone())
                .with_controls(settings.app_controls.clone());
            *catalog_state.rookery.lock().unwrap() = world;
            *catalog_state.orbital.lock().unwrap() = orbital;

            // Restore persisted color shift rates for built-in scenes
            if let Some(rate) = settings
                .app_controls
                .get("koi-pond")
                .and_then(|m| m.get("color_speed"))
                .and_then(|v| v.parse::<f32>().ok())
                && let Ok(mut k) = catalog_state.koi.lock()
            {
                k.set_color_shift_rate(rate);
            }
            if let Some(rate) = settings
                .app_controls
                .get("cosmic-nebula")
                .and_then(|m| m.get("color_speed"))
                .and_then(|v| v.parse::<f32>().ok())
                && let Ok(mut n) = catalog_state.nebula.lock()
            {
                n.set_color_shift_rate(rate);
            }
            if let Some(rate) = settings
                .app_controls
                .get("shinjuku-rain")
                .and_then(|m| m.get("color_speed"))
                .and_then(|v| v.parse::<f32>().ok())
                && let Ok(mut s) = catalog_state.shinjuku.lock()
            {
                s.set_color_shift_rate(rate);
            }
            let world_arc = catalog_state.rookery.clone();

            // Milestone 2 & 4 Offline Time-Delta Engine: catch up progression across all apps
            if let Some(last_run) = settings.last_run_utc {
                let elapsed_secs = (Utc::now() - last_run).num_seconds().max(0) as f64;
                if elapsed_secs > 0.0 {
                    log::info!("offline time-delta catch-up: advancing {elapsed_secs:.1}s");
                    catalog_state.on_wake_all(elapsed_secs);
                }
            }

            settings.touch_running(Utc::now());
            if let Err(e) = settings.save(&settings_path) {
                log::warn!("failed to write initial settings heartbeat: {e}");
            }

            let resource_dir = app.path().resource_dir().ok();
            let apps_dir = Some(resolve_apps_dir(&config_dir, resource_dir.as_deref()));
            if let Some(ref d) = apps_dir {
                let _ = std::fs::create_dir_all(d);
                log::info!("external apps directory resolved to {}", d.display());
                crate::webview_sandbox::init_apps_dir(d.clone());
            }

            let initial_app = settings.active_app.clone();
            let initial_factory = AppCatalog::create_scene_factory_with_dir(
                &initial_app,
                catalog_state.clone(),
                apps_dir.as_deref(),
            );

            let gpu = Gpu::new_blocking()?;
            let renderer = Renderer::spawn(
                gpu.clone(),
                initial_factory,
                Arc::new(|| {
                    let pos = rookery_platform::cursor_position();
                    let btns = rookery_platform::mouse_buttons();
                    let mouse_delta = rookery_platform::take_mouse_delta();
                    let pk = rookery_platform::flight_keys();
                    RawPointer {
                        position: pos,
                        left_down: btns.left,
                        right_down: btns.right,
                        mouse_delta,
                        keys: FlightKeys {
                            up: pk.up,
                            down: pk.down,
                            left: pk.left,
                            right: pk.right,
                            space: pk.space,
                            shift: pk.shift,
                        },
                    }
                }),
            )?;
            renderer.set_theme_color(AppCatalog::theme_color_with_dir(
                &initial_app,
                apps_dir.as_deref(),
            ));

            let initial_settings = settings.clone();
            let initial_manifests = AppCatalog::all_manifests(apps_dir.as_deref());
            let host_state = HostState {
                settings_path,
                world_path,
                orbital_path,
                apps_dir,
                cached_manifests: Mutex::new(initial_manifests),
                world: world_arc,
                catalog_state,
                audio,
                layer: desktop_layer(),
                renderer: Mutex::new(Some(renderer)),
                gpu: gpu.clone(),
                inner: Mutex::new(HostInner {
                    settings,
                    interaction: Interaction::new(),
                    user_paused: false,
                    power: PowerState::Ac,
                    screens_asleep: false,
                    displays: BTreeMap::new(),
                }),
                popover_visible: AtomicBool::new(false),
                hotkey_recording: AtomicBool::new(false),
                settings_dirty: AtomicBool::new(false),
                world_dirty: AtomicBool::new(false),
                orbital_dirty: AtomicBool::new(false),
                shutting_down: AtomicBool::new(false),
            };
            app.manage(host_state);

            let handle = app.handle();
            monitors::reconcile_on_main_thread(handle);
            tray::setup_tray(handle)?;
            popover::prewarm(handle);

            hotkey::sync_all_hotkeys_best_effort(handle, &initial_settings, false);

            spawn_governor_thread(handle.clone());
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build Rookery Tauri host");

    app.run(|app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            let state = app_handle.state::<HostState>();
            if !state.shutting_down.load(Ordering::SeqCst) {
                // Closing the on-demand popover window must not exit the background host.
                api.prevent_exit();
            }
        }
    });
}

fn resolve_apps_dir(
    config_dir: &std::path::Path,
    resource_dir: Option<&std::path::Path>,
) -> std::path::PathBuf {
    // In debug builds, prefer the local workspace `apps/` directory for fast live iteration.
    if cfg!(debug_assertions) {
        let mut dev_candidates = vec![
            std::path::PathBuf::from("apps"),
            std::path::PathBuf::from("../apps"),
        ];
        if let Some(workspace_root) = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent() {
            dev_candidates.push(workspace_root.join("apps"));
        }
        for candidate in dev_candidates {
            if candidate.is_dir() {
                return std::fs::canonicalize(&candidate).unwrap_or(candidate);
            }
        }
    }

    // In installed release bundles, seed bundled SDK apps from the read-only bundle
    // resource directory into the writable user config directory (`<config_dir>/apps`).
    let user_apps_dir = config_dir.join("apps");
    if let Some(bundled_apps) = resource_dir.map(|r| r.join("apps")).filter(|p| p.is_dir()) {
        if let Err(e) = seed_bundled_apps(&bundled_apps, &user_apps_dir) {
            log::warn!(
                "failed to seed bundled apps from {} to {}: {e}",
                bundled_apps.display(),
                user_apps_dir.display()
            );
        }
        return user_apps_dir;
    }

    // Fallback for unbundled release binaries run from a source checkout.
    for candidate in [
        std::path::PathBuf::from("apps"),
        std::path::PathBuf::from("../apps"),
    ] {
        if candidate.is_dir() {
            return std::fs::canonicalize(&candidate).unwrap_or(candidate);
        }
    }

    user_apps_dir
}

/// Recursively sync bundled apps from `src` (read-only app bundle resources) into
/// `dst` (writable user config directory).
///
/// Code and manifest files are refreshed when changed so app upgrades propagate cleanly,
/// while files inside `media/` directories are only copied if missing so user-dropped
/// GIFs/videos and custom apps are never overwritten or deleted.
fn seed_bundled_apps(src: &std::path::Path, dst: &std::path::Path) -> std::io::Result<()> {
    seed_bundled_apps_inner(src, dst, false)
}

fn seed_bundled_apps_inner(
    src: &std::path::Path,
    dst: &std::path::Path,
    preserve_existing: bool,
) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let src_path = entry.path();
        let dst_path = dst.join(&file_name);
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            let is_media_dir = preserve_existing
                || file_name
                    .to_str()
                    .is_some_and(|n| n.eq_ignore_ascii_case("media"));
            seed_bundled_apps_inner(&src_path, &dst_path, is_media_dir)?;
        } else if file_type.is_file() {
            if preserve_existing && dst_path.exists() {
                continue;
            }
            let needs_copy = match (std::fs::read(&src_path), std::fs::read(&dst_path)) {
                (Ok(src_bytes), Ok(dst_bytes)) => src_bytes != dst_bytes,
                (Ok(_), Err(_)) => true,
                (Err(e), _) => return Err(e),
            };
            if needs_copy {
                std::fs::copy(&src_path, &dst_path)?;
            }
        }
    }
    Ok(())
}

fn spawn_governor_thread(app: AppHandle) {
    std::thread::Builder::new()
        .name("rookery-governor".into())
        .spawn(move || {
            let mut occ_probe = occlusion_probe();
            let mut pwr_probe = power_probe();
            let mut ticks: u64 = 0;

            loop {
                std::thread::sleep(Duration::from_secs(1));
                ticks = ticks.wrapping_add(1);

                let state = app.state::<HostState>();
                if state.shutting_down.load(Ordering::SeqCst) {
                    break;
                }

                // Periodically reconcile monitors on the main thread (hotplug / resolution).
                if ticks.is_multiple_of(2) {
                    let app_for_reconcile = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        monitors::reconcile_on_main_thread(&app_for_reconcile);
                    });
                }

                let display_infos: Vec<DisplayInfo> = {
                    let Ok(inner) = state.inner.lock() else {
                        continue;
                    };
                    inner.displays.values().map(|d| d.info.clone()).collect()
                };

                let occlusion_states = occ_probe.query_state(&display_infos);
                let power = pwr_probe.query();
                let asleep = screens_asleep();

                let mut woke_from_sleep = false;
                if let Ok(mut inner) = state.inner.lock() {
                    if inner.screens_asleep && !asleep {
                        woke_from_sleep = true;
                    }
                    inner.power = power;
                    inner.screens_asleep = asleep;
                    for (info, occ) in display_infos.iter().zip(occlusion_states) {
                        if let Some(d) = inner.displays.get_mut(&info.id) {
                            d.occluded = occ.occluded;
                            d.uncovered = occ.uncovered;
                        }
                    }

                    // 5-minute settings heartbeat for Milestone 2's offline time-delta engine.
                    if ticks.is_multiple_of(300) {
                        inner.settings.touch_running(Utc::now());
                        if let Err(e) = inner.settings.save(&state.settings_path) {
                            log::debug!("heartbeat save failed: {e}");
                        }
                    }
                }

                if woke_from_sleep {
                    log::info!(
                        "screens woke from sleep, reconciling wallpaper windows immediately"
                    );
                    let app_for_reconcile = app.clone();
                    let _ = app.run_on_main_thread(move || {
                        monitors::reconcile_on_main_thread(&app_for_reconcile);
                    });
                }

                // Flush any deferred settings or world/orbital state saves from UI actions
                state.flush_dirty_state();

                // 1-minute periodic world & orbital autosave
                if ticks.is_multiple_of(60) {
                    if let Ok(mut w) = state.world.lock()
                        && let Err(e) = w.save_atomic(&state.world_path)
                    {
                        log::debug!("world autosave failed: {e}");
                    }
                    if let Ok(o) = state.catalog_state.orbital.lock()
                        && let Err(e) = o.save_atomic(&state.orbital_path)
                    {
                        log::debug!("orbital autosave failed: {e}");
                    }
                }

                // Milestone 4: Playlist and Day-Night Scheduler
                let (sched_mode, active_app, interval_mins, day_night, favs) = {
                    let Ok(inner) = state.inner.lock() else {
                        continue;
                    };
                    (
                        inner.settings.schedule_mode,
                        inner.settings.active_app.clone(),
                        inner.settings.schedule_interval_mins,
                        inner.settings.day_night_mapping.clone(),
                        inner.settings.favorite_apps.clone(),
                    )
                };

                match sched_mode {
                    ScheduleMode::Manual => {}
                    ScheduleMode::DayNight => {
                        let hour = chrono::Local::now().hour();
                        let target = day_night.app_for_hour(hour);
                        if target != active_app {
                            let _ = state.switch_app(&app, target);
                        }
                    }
                    ScheduleMode::Interval => {
                        let interval_secs = (interval_mins.max(1) * 60) as u64;
                        if ticks.is_multiple_of(interval_secs) {
                            let all_manifests = state.manifests();
                            let mut pool: Vec<String> = all_manifests
                                .iter()
                                .filter(|m| favs.is_empty() || favs.contains(&m.metadata.id))
                                .map(|m| m.metadata.id.clone())
                                .collect();
                            if pool.is_empty() {
                                pool = all_manifests.into_iter().map(|m| m.metadata.id).collect();
                            }
                            if !pool.is_empty() {
                                let cur_pos =
                                    pool.iter().position(|a| a == &active_app).unwrap_or(0);
                                let next_app = &pool[(cur_pos + 1) % pool.len()];
                                let _ = state.switch_app(&app, next_app);
                            }
                        }
                    }
                }

                state.recompute_budgets();
                state.emit_status_if_popover_open(&app);
            }
        })
        .expect("failed to spawn governor thread");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_bundled_apps_copies_fresh_and_preserves_user_media() {
        let src = tempfile::tempdir().expect("src tempdir");
        let dst = tempfile::tempdir().expect("dst tempdir");

        let src_app = src.path().join("dynamic-wallpaper");
        let src_media = src_app.join("media");
        std::fs::create_dir_all(&src_media).expect("create src media");
        std::fs::write(src_app.join("rookery.toml"), "version = \"1.0.0\"\n").unwrap();
        std::fs::write(src_app.join("index.html"), "<html>v1</html>").unwrap();
        std::fs::write(src_media.join("ambient-twilight-loop.gif"), b"GIF89a-v1").unwrap();

        // First seed on fresh install
        seed_bundled_apps(src.path(), dst.path()).expect("initial seed");
        let dst_app = dst.path().join("dynamic-wallpaper");
        assert_eq!(
            std::fs::read_to_string(dst_app.join("index.html")).unwrap(),
            "<html>v1</html>"
        );
        assert_eq!(
            std::fs::read(dst_app.join("media/ambient-twilight-loop.gif")).unwrap(),
            b"GIF89a-v1"
        );

        // User drops custom media and a custom app into their writable apps dir
        std::fs::write(dst_app.join("media/my-video.mp4"), b"user-video").unwrap();
        std::fs::write(
            dst_app.join("media/ambient-twilight-loop.gif"),
            b"user-edited",
        )
        .unwrap();
        let custom_app = dst.path().join("my-custom-app");
        std::fs::create_dir_all(&custom_app).unwrap();
        std::fs::write(custom_app.join("rookery.toml"), "id = \"custom\"\n").unwrap();

        // Simulate app upgrade with updated bundled code & media
        std::fs::write(src_app.join("index.html"), "<html>v2</html>").unwrap();
        std::fs::write(src_media.join("ambient-twilight-loop.gif"), b"GIF89a-v2").unwrap();

        seed_bundled_apps(src.path(), dst.path()).expect("upgrade seed");

        // Code is refreshed to v2, while user media and custom apps are preserved untouched
        assert_eq!(
            std::fs::read_to_string(dst_app.join("index.html")).unwrap(),
            "<html>v2</html>"
        );
        assert_eq!(
            std::fs::read(dst_app.join("media/my-video.mp4")).unwrap(),
            b"user-video"
        );
        assert_eq!(
            std::fs::read(dst_app.join("media/ambient-twilight-loop.gif")).unwrap(),
            b"user-edited"
        );
        assert!(custom_app.join("rookery.toml").is_file());
    }
}
