mod profile;
// Kindlia KUAL 入口与主机无设备预览入口。
use kindlia_app::{
    pages,
    store::{self, Config},
    Kindlia,
};
use kn_render::{FontId, FontStore};
use std::{path::Path, time::Duration};

fn load_fonts(fonts: &mut FontStore, config: &Config, root: &Path) -> Result<Vec<FontId>, String> {
    let started = std::time::Instant::now();
    let mut paths: Vec<std::path::PathBuf> = config
        .font_paths
        .iter()
        .map(|p| {
            let p = Path::new(p);
            if p.is_absolute() {
                p.to_path_buf()
            } else {
                root.join(p)
            }
        })
        .collect();
    paths.extend(
        [
            "/usr/java/lib/fonts/STHeitiMedium.ttf",
            "/usr/java/lib/fonts/TBGothicMed_213.ttf",
            "/usr/java/lib/fonts/TBMinchoMedium_213.ttf",
            "/usr/java/lib/fonts/MTChineseSurrogates.ttf",
            "/usr/java/lib/fonts/code2000.ttf",
            "C:/Windows/Fonts/msyh.ttc",
            "C:/Windows/Fonts/YuGothR.ttc",
            "C:/Windows/Fonts/meiryo.ttc",
            "C:/Windows/Fonts/simhei.ttf",
        ]
        .iter()
        .map(std::path::PathBuf::from),
    );
    let mut chain = vec![];
    let mut seen = std::collections::HashSet::new();
    for path in paths {
        if !path.exists() {
            continue;
        }
        if !seen.insert(path.canonicalize().unwrap_or_else(|_| path.clone())) {
            continue;
        }
        match fonts.load_file(&path) {
            Ok(font) => chain.push(font),
            Err(e) => log::warn!("[font] {}: {e}", path.display()),
        }
    }
    let primary_available = !chain.is_empty();
    // Keep the source project's compact symbols/emoji fallback at the end of every UI/reader chain.
    for bytes in [
        include_bytes!("../data/KinNovelSymbols.ttf").as_slice(),
        include_bytes!("../data/NotoEmoji-subset.ttf").as_slice(),
    ] {
        chain.push(
            fonts
                .load_static(bytes)
                .map_err(|e| format!("内置字体加载失败: {e}"))?,
        );
    }
    if !primary_available {
        return Err("找不到字体，请在 config.toml 的 font_paths 中配置中日文字体".into());
    }
    // 回退链能否覆盖常用假名明确记录；不假设系统中文字体一定覆盖日文。
    for ch in ['あ', 'ア', '漢'] {
        let supported = chain.iter().any(|font| fonts.has_char(*font, ch));
        if !supported {
            log::warn!("[font] 缺少基础字形: {ch}");
        } else {
            log::debug!("[font] {ch}: supported=true");
        }
    }
    let (heap, backed) = fonts.backing_bytes();
    log::info!(
        "[font] loaded={} heap_bytes={heap} file_or_static_bytes={backed} elapsed_ms={:.1}",
        chain.len(),
        started.elapsed().as_secs_f64() * 1000.
    );
    Ok(chain)
}

fn start_page(args: &[String]) -> Option<Box<dyn kn_ui::Page<Kindlia>>> {
    let key = |i: usize| kindlia_app::model::NovelKey {
        provider_id: args[i + 1].clone(),
        novel_id: args[i + 2].clone(),
    };
    if let Some(i) = args
        .iter()
        .position(|s| s == "--read")
        .filter(|i| args.len() > i + 3)
    {
        Some(Box::new(pages::reader::ReaderPage::new(
            key(i),
            args[i + 3].clone(),
        )))
    } else if let Some(i) = args
        .iter()
        .position(|s| s == "--book")
        .filter(|i| args.len() > i + 2)
    {
        Some(Box::new(pages::book::BookPage::new(key(i))))
    } else if let Some(i) = args
        .iter()
        .position(|s| s == "--wenku")
        .filter(|i| args.len() > i + 1)
    {
        Some(Box::new(pages::cloud::CloudPage::new(
            pages::cloud::Mode::WenkuBook(args[i + 1].clone()),
        )))
    } else if args.iter().any(|s| s == "--discover") {
        Some(Box::new(pages::library::LibraryPage::discover()))
    } else {
        None
    }
}

fn preview(
    args: &[String],
    root: std::path::PathBuf,
    config: Config,
    output: &str,
) -> Result<(), String> {
    let mut fonts = FontStore::new();
    let chain = load_fonts(&mut fonts, &config, &root)?;
    let app = Kindlia::new(
        root,
        config,
        chain,
        1236,
        1648,
        300,
        kn_platform::Frontlight::detect(None),
    )?;
    let settings = args
        .iter()
        .any(|s| s == "--settings")
        .then(|| pages::settings::SettingsPage::new(&app));
    let mut headless = kn_ui::Headless::new(app, fonts, 1236, 1648).map_err(|e| e.to_string())?;
    if let Some(page) = settings {
        headless.push(Box::new(page));
    }
    if let Some(page) = start_page(args) {
        headless.push(page);
    }
    headless.settle(Duration::from_secs(5));
    for i in 0..args.len() {
        let kind = match args[i].as_str() {
            "--tap" | "--tap-hit" => Some(kn_platform::GestureKind::Tap),
            "--swipe-left" => Some(kn_platform::GestureKind::SwipeLeft),
            "--swipe-right" => Some(kn_platform::GestureKind::SwipeRight),
            "--swipe-down" => Some(kn_platform::GestureKind::SwipeDown),
            _ => None,
        };
        if let Some(kind) = kind {
            let (x, y) = if args[i] == "--tap-hit" {
                let id = args
                    .get(i + 1)
                    .ok_or("--tap-hit 需要命中 ID")?
                    .parse::<u32>()
                    .map_err(|_| "无效命中 ID")?;
                let _ = headless.frame();
                let r = headless
                    .hits()
                    .rect_of(kn_ui::HitId(id))
                    .ok_or_else(|| format!("页面不存在命中 {id}"))?;
                (r.x + r.w as i32 / 2, r.y + r.h as i32 / 2)
            } else if kind == kn_platform::GestureKind::Tap {
                let value = args.get(i + 1).ok_or("--tap 需要 X,Y")?;
                let (x, y) = value.split_once(',').ok_or("--tap 需要 X,Y")?;
                (
                    x.parse().map_err(|_| "无效 X")?,
                    y.parse().map_err(|_| "无效 Y")?,
                )
            } else {
                (800, 800)
            };
            headless.input(&kn_platform::InputEvent::Gesture(kn_platform::Gesture {
                kind,
                start: (x, y),
                end: (x, y),
                duration_ms: 100,
            }));
            headless.settle(Duration::from_secs(3));
        }
    }
    // Rendering can enqueue cover requests; settle those before exporting the final image.
    let _ = headless.frame();
    headless.settle(Duration::from_secs(3));
    let (frame, _) = headless.frame();
    if output.to_ascii_lowercase().ends_with(".png") {
        let mut file = std::io::BufWriter::new(std::fs::File::create(output).map_err(|e| e.to_string())?);
        frame.write_png(&mut file).map_err(|e| e.to_string())?;
        use std::io::Write;
        file.flush().map_err(|e| e.to_string())?;
    } else {
        use std::io::Write;
        let mut file = std::fs::File::create(output).map_err(|e| e.to_string())?;
        write!(file, "P5\n{} {}\n255\n", frame.width(), frame.height())
            .map_err(|e| e.to_string())?;
        for y in 0..frame.height() {
            file.write_all(frame.row(y)).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// 默认普通 UI 波形: 黑白 REAGL 机型走 REAGL (硬件残影抑制、无闪屏、不降级为 DU);
/// 彩屏与不支持 REAGL 的旧机型用 GL16 (避免 CFA 下 AUTO 选出局部闪刷或 GLR16 警告)。
fn default_ui_waveform(info: &kn_platform::DeviceInfo) -> kn_platform::Waveform {
    if info.supports_reagl && info.bytes_per_pixel == 1 {
        kn_platform::Waveform::Reagl
    } else {
        kn_platform::Waveform::Gl16
    }
}

/// 允许通过 `KN_UI_WFM=reagl|auto|gl16|gc16` 在设备上做对比测试, 未设置或无效时回退默认策略。
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn ui_waveform_for(info: &kn_platform::DeviceInfo) -> kn_platform::Waveform {
    match std::env::var("KN_UI_WFM")
        .ok()
        .as_deref()
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("reagl") => kn_platform::Waveform::Reagl,
        Some("auto") => kn_platform::Waveform::Auto,
        Some("gl16") => kn_platform::Waveform::Gl16,
        Some("gc16") => kn_platform::Waveform::Gc16,
        _ => default_ui_waveform(info),
    }
}

#[cfg(target_os = "linux")]
fn device(root: std::path::PathBuf, config: Config) -> Result<(), String> {
    use kn_platform::{Display, FbinkDisplay, GestureConfig, InputReader, PowerMonitor};
    log::info!("kindlia {}", env!("CARGO_PKG_VERSION"));
    let mut display = FbinkDisplay::open().map_err(|e| e.to_string())?;
    let info = display.info().clone();
    let orientation = std::env::var("KN_ORIENTATION").unwrap_or_default();
    let upside_down = info.has_gsensor()
        && kn_platform::input::startup_upside_down(&info.device_name, &orientation);
    if info.has_gsensor() {
        display.assume_fb_upside_down(upside_down);
        display.set_rotation(kn_platform::Rotation::new(if upside_down { 2 } else { 0 }));
    }
    kindlia_app::crash::install(&root);
    let crash_notice = kindlia_app::crash::take_notice(&root);
    let mut fonts = FontStore::new();
    let chain = load_fonts(&mut fonts, &config, &root)?;
    let mut app = Kindlia::new(
        root,
        config,
        chain,
        info.width,
        info.height,
        info.dpi,
        kn_platform::Frontlight::detect(info.caps),
    )?;
    app.startup_notice = crash_notice;
    let mut input =
        InputReader::open(&info, GestureConfig::default()).map_err(|e| e.to_string())?;
    if upside_down {
        input.set_rotation(kn_platform::Rotation::new(2));
    }
    kn_platform::display::set_swipe_steps(app.config.swipe_steps.clamp(6, 60));
    let policy = kn_ui::RefreshPolicy {
        full_refresh_every: app.config.full_refresh_every.min(30) as f32,
        supports_reagl: info.supports_reagl,
        flash_every_turn: app.config.page_flash,
        ui_mode: if app.config.ui_refresh_mode == "classic" {
            kn_ui::UiRefreshMode::Classic
        } else {
            kn_ui::UiRefreshMode::Smooth
        },
        ui_waveform: ui_waveform_for(&info),
        ..Default::default()
    };
    kn_ui::run(
        app,
        Box::new(display),
        fonts,
        input,
        PowerMonitor::start(),
        kn_ui::RefreshScheduler::new(info.width, info.height, policy),
    )
    .map_err(|e| e.to_string())
}
#[cfg(not(target_os = "linux"))]
fn device(_root: std::path::PathBuf, _config: Config) -> Result<(), String> {
    Err("设备入口只支持 Kindle；主机请用 --preview output.pgm".into())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    #[cfg(target_os = "linux")]
    if args.len() == 3 && matches!(args[1].as_str(), "--hide-titlebar" | "--restore-titlebar") {
        let path = std::path::Path::new(&args[2]);
        let result = if args[1] == "--hide-titlebar" {
            kn_platform::titlebar::hide(path)
        } else {
            kn_platform::titlebar::restore(path)
        };
        if let Err(e) = result {
            log::error!("[titlebar] {} failed: {e}", args[1]);
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.iter().any(|s| s == "--refresh-display") {
        kn_platform::display::refresh_system_screen().map_err(|e| e.to_string())?;
        log::info!("[display] 已刷新原生画面");
        return Ok(());
    }
    if args.iter().any(|s| s == "--restore-display") {
        #[cfg(target_os = "linux")]
        kn_platform::display::restore_after_crash();
        return Ok(());
    }
    if args.iter().any(|s| s == "--help") {
        println!("Kindlia\n  --preview OUT.pgm [--discover | --book PROVIDER NOVEL | --read PROVIDER NOVEL CHAPTER]\n  [--settings | --wenku NOVEL] [--offline] [--tap X,Y] [--swipe-left | --swipe-right]\n  --check-volume NOVEL VOLUME [--human] (不启动 UI)\n  --profile-epub FILE (本地离线性能采样，不启动 UI)\n数据目录：KINDLIA_HOME，设备默认 /mnt/us/extensions/kindlia");
        return Ok(());
    }
    let root = store::root_dir();
    kindlia_app::update_install::recover_install(&root);
    if args.iter().any(|s| s == "--recover-update") {
        return Ok(());
    }
    kindlia_app::migration::device(&root)?;
    if args.iter().any(|s| s == "--migrate-data") {
        println!("Kindlia data migration complete");
        return Ok(());
    }
    let mut config = Config::load(&root)?;
    if args.iter().any(|s| s == "--offline") {
        config.offline = true;
    }
    if let Some(i) = args.iter().position(|s| s == "--profile-epub") {
        return profile::run(
            args.get(i + 1).ok_or("--profile-epub 需要本地 EPUB 路径")?,
            root,
            config,
        );
    }
    if let Some(i) = args.iter().position(|s| s == "--check-volume") {
        let novel = args
            .get(i + 1)
            .ok_or("--check-volume 需要小说 ID 和卷文件名")?;
        let volume = args.get(i + 2).ok_or("--check-volume 需要卷文件名")?;
        let mut api = kindlia_app::api::ApiClient::new(
            &config.api_base_url,
            config.timeout_secs,
            config.strict_tls,
        )?;
        api.configure_gateway(
            config.gateway_enabled,
            &config.gateway_url,
            &config.gateway_key,
        )?;
        let store = store::Store::new(root, &config.api_base_url);
        let repo = kindlia_app::repository::Repository {
            api,
            store,
            offline: false,
        };
        let key = pages::cloud::open_volume(
            &repo,
            &config,
            novel,
            volume,
            args.iter().any(|s| s == "--human"),
        )?;
        let book = kindlia_app::epub::index(&repo.store, &key)?;
        println!("EPUB OK: {} chapters={}", book.title, book.chapters.len());
        return Ok(());
    }
    if let Some(i) = args.iter().position(|s| s == "--preview") {
        preview(
            &args,
            root,
            config,
            args.get(i + 1).ok_or("--preview 需要输出文件名")?,
        )
    } else {
        device(root, config)
    }
}
fn main() {
    kindlia_app::logging::init();
    if let Err(e) = run() {
        log::error!("[kindlia] {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::default_ui_waveform;
    use kn_platform::{DeviceInfo, Waveform};

    #[test]
    fn default_ui_waveform_selects_reagl_for_bw_reagl_and_gl16_for_color_or_legacy() {
        let base = DeviceInfo {
            bytes_per_pixel: 1,
            supports_reagl: true,
            ..DeviceInfo::default()
        };
        assert_eq!(
            default_ui_waveform(&DeviceInfo {
                is_mtk: true,
                ..base.clone()
            }),
            Waveform::Reagl
        );
        assert_eq!(
            default_ui_waveform(&DeviceInfo {
                is_mtk: false,
                ..base.clone()
            }),
            Waveform::Reagl
        );
        assert_eq!(
            default_ui_waveform(&DeviceInfo {
                is_mtk: true,
                bytes_per_pixel: 3,
                ..base.clone()
            }),
            Waveform::Gl16
        );
        assert_eq!(
            default_ui_waveform(&DeviceInfo {
                is_mtk: true,
                bytes_per_pixel: 4,
                ..base.clone()
            }),
            Waveform::Gl16
        );
        assert_eq!(
            default_ui_waveform(&DeviceInfo {
                supports_reagl: false,
                ..base
            }),
            Waveform::Gl16
        );
    }
}
