use crate::{model::NovelKey, Kindlia};
use kn_render::{Bitmap, Rect};
use kn_ui::widgets::{self, Ink};
use kn_ui::{Cx, Page, PageId};

pub const STYLE_KEY: &str = "sleep_cover_style";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepCoverStyle {
    Classic,
    ImageOnly,
}

impl SleepCoverStyle {
    pub fn from_str(s: &str) -> Self {
        if s == "image" {
            Self::ImageOnly
        } else {
            Self::Classic
        }
    }
}

pub fn restore(cx: &mut Cx<Kindlia>) {
    if let Ok(bytes) = std::fs::read(cx.app.repo.store.data_path("sleep_cover.json")) {
        if let Ok(key) = serde_json::from_slice(&bytes) {
            prepare(cx, key);
        }
    }
}

pub fn prepare(cx: &mut Cx<Kindlia>, key: NovelKey) {
    if !cx.app.config.sleep_cover || cx.app.sleep_request.as_ref() == Some(&key) {
        return;
    }
    cx.app.sleep_request = Some(key.clone());
    let repo = cx.app.repo.clone();
    // 按整屏分辨率拉取高清封面，兼顾「仅封面图片」与「经典」两种样式。
    let size = (cx.width.max(1), cx.height.max(1));
    cx.spawn_app(move || {
        let _ = crate::store::atomic_write(
            &repo.store.data_path("sleep_cover.json"),
            &serde_json::to_vec(&key).unwrap_or_default(),
            true,
        );
        let image = crate::covers::for_book(&repo, &key, size).ok();
        Box::new(move |app: &mut Kindlia| {
            if app.sleep_request.as_ref() == Some(&key) {
                app.sleep_image = image;
            }
        })
    });
}

fn title_card_lines(title: &str, ink: &Ink, size: f32, max_w: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut rest: Vec<char> = title.chars().collect();
    while !rest.is_empty() && lines.len() < 5 {
        let mut n = rest.len();
        while n > 1 && ink.width(&rest[..n].iter().collect::<String>(), size) > max_w {
            n -= 1;
        }
        lines.push(rest.drain(..n).collect::<String>());
    }
    lines
}

fn draw_title_card(
    ink: &mut Ink,
    frame: &mut Bitmap,
    theme: &kn_ui::Theme,
    m: &widgets::Metrics,
    bounds: Rect,
    title: &str,
    footer: Option<&str>,
) {
    let card_h = (bounds.h as f32 * 0.78).round().max(1.0) as u32;
    let card_w = ((card_h as f32 * 0.72).round() as u32)
        .min(bounds.w * 4 / 5)
        .max(1);
    let card = Rect::new(
        bounds.x + (bounds.w as i32 - card_w as i32) / 2,
        bounds.y + (bounds.h as i32 - card_h as i32) / 2,
        card_w,
        card_h,
    );
    let shadow_off = (4.0 * m.scale).round().max(2.0) as i32;
    frame.rounded_rect(
        Rect::new(card.x + shadow_off, card.y + shadow_off, card.w, card.h),
        m.radius,
        Some(theme.mid),
        None,
        0,
    );
    frame.rounded_rect(card, m.radius, Some(theme.background), Some(theme.foreground), 2);
    let inset = (m.margin as i32 / 3).max(8);
    if card.w > 2 * inset as u32 + 8 && card.h > 2 * inset as u32 + 8 {
        frame.rounded_rect(
            card.inflate(-inset),
            (m.radius / 2).max(4),
            None,
            Some(theme.mid),
            1,
        );
    }
    let size = m.title * 1.25;
    let lines = title_card_lines(
        title,
        ink,
        size,
        (card.w as i32 - 2 * inset - m.margin as i32).max(40) as f32,
    );
    let line_h = (size * 1.5) as i32;
    let mut y = card.y + (card.h as i32 - line_h * lines.len() as i32) / 2;
    for line in &lines {
        ink.text_centered(
            frame,
            Rect::new(
                card.x + inset,
                y,
                (card.w as i32 - 2 * inset).max(1) as u32,
                line_h as u32,
            ),
            line,
            size,
            theme.foreground,
        );
        y += line_h;
    }
    if let Some(label) = footer {
        let fh = (m.tiny * 1.4) as i32;
        ink.text_centered(
            frame,
            Rect::new(
                card.x + inset,
                card.bottom() - inset - fh - m.margin as i32 / 3,
                (card.w as i32 - 2 * inset).max(1) as u32,
                fh as u32,
            ),
            label,
            m.tiny,
            theme.muted,
        );
    }
}

pub struct SleepPage(pub Option<Bitmap>);
impl Page<Kindlia> for SleepPage {
    fn on_input(
        &mut self,
        _: &mut Cx<Kindlia>,
        _: &kn_platform::InputEvent,
    ) -> kn_ui::Transition<Kindlia> {
        kn_ui::Transition::None
    }
    fn id(&self) -> PageId {
        PageId(59)
    }
    fn render(&mut self, cx: &mut Cx<Kindlia>, frame: &mut Bitmap) {
        frame.fill_rect(frame.bounds(), cx.theme.background);
        let theme = cx.theme;
        let m = cx.app.metrics;
        let style = SleepCoverStyle::from_str(&cx.app.config.sleep_cover_style);
        let (w, h) = (cx.width as i32, cx.height as i32);
        let side = m.margin as i32;
        let last = cx
            .app
            .repo
            .store
            .shelf()
            .ok()
            .and_then(|v| v.into_iter().find(|b| b.progress.is_some()));
        let title_fallback = last
            .as_ref()
            .map(|b| b.title.as_str())
            .filter(|t| !t.is_empty())
            .unwrap_or("Kindlia");
        let mut ink = Ink {
            fonts: cx.fonts,
            glyphs: cx.glyphs,
            chain: &cx.app.ui_fonts,
        };

        if style == SleepCoverStyle::ImageOnly {
            if let Some(src) = &self.0 {
                let image = src.fit_within(cx.width, cx.height).dithered();
                let x = (w - image.width() as i32) / 2;
                let y = (h - image.height() as i32) / 2;
                frame.blit(&image, image.bounds(), x, y);
            } else {
                let bounds = Rect::new(
                    side,
                    side,
                    (w - 2 * side).max(1) as u32,
                    (h - 2 * side).max(1) as u32,
                );
                draw_title_card(
                    &mut ink,
                    frame,
                    &theme,
                    &m,
                    bounds,
                    title_fallback,
                    Some("Kindlia · 休眠中"),
                );
            }
            return;
        }

        // 经典模式: 上方装帧感封面 / 书名卡, 下方分三行展示书名、章节与阅读进度
        let shadow_off = (4.0 * m.scale).round().max(2.0) as i32;
        let info_h = (m.title * 1.4 + m.small * 1.45 + m.tiny * 1.5) as i32 + side;
        let info_top = h - info_h;
        let area = Rect::new(
            side,
            side,
            (w - 2 * side).max(1) as u32,
            (info_top - side * 3 / 2).max(1) as u32,
        );
        let max_bw = area.w.saturating_sub(shadow_off as u32 + 4).max(1);
        let max_bh = area.h.saturating_sub(shadow_off as u32 + 4).max(1);
        if let Some(src) = &self.0 {
            let image = src.fit_within(max_bw, max_bh).dithered();
            let x = area.x + (area.w as i32 - image.width() as i32) / 2;
            let y = area.y + (area.h as i32 - image.height() as i32) / 2;
            frame.fill_rect(
                Rect::new(x + shadow_off, y + shadow_off, image.width(), image.height()),
                theme.mid,
            );
            frame.blit(&image, image.bounds(), x, y);
            frame.rounded_rect(
                Rect::new(x, y, image.width(), image.height()).inflate(1),
                0,
                None,
                Some(theme.foreground),
                1,
            );
        } else {
            draw_title_card(&mut ink, frame, &theme, &m, area, title_fallback, None);
        }

        frame.fill_rect(
            Rect::new(side, info_top, (w - 2 * side).max(1) as u32, 1),
            theme.mid,
        );
        let mut y = info_top + side / 2;
        if let Some(book) = &last {
            let name = ink.fit(&book.title, m.title, (w - 2 * side) as f32);
            ink.text(frame, side, y, &name, m.title, theme.foreground);
            y += (m.title * 1.4) as i32;
            if let Some(p) = &book.progress {
                let chapter_txt = if p.chapter_title.is_empty() {
                    "正在阅读".to_string()
                } else {
                    p.chapter_title.clone()
                };
                let chapter = ink.fit(&chapter_txt, m.small, (w - 2 * side) as f32);
                ink.text(frame, side, y, &chapter, m.small, theme.muted);
                let prog = if p.pages > 0 {
                    let page = p.page.max(1).min(p.pages);
                    let pct = (page * 100 / p.pages).min(100);
                    Some(format!("第 {page} / {} 页 · {pct}%", p.pages))
                } else if p.page > 0 {
                    Some(format!("第 {} 页", p.page))
                } else {
                    None
                };
                if let Some(prog) = prog {
                    let pw = ink.width(&prog, m.tiny).ceil() as i32;
                    let py = h - side / 2 - (m.tiny * 1.3) as i32;
                    let label_w = ink.width("Kindlia · 休眠中", m.tiny).ceil() as i32;
                    let max_pw = (w - 2 * side - label_w - side / 2).max(0);
                    if pw <= max_pw {
                        ink.text(frame, side, py, &prog, m.tiny, theme.muted);
                    }
                }
            }
        }
        let label = "Kindlia · 休眠中";
        let lw = ink.width(label, m.tiny).ceil() as i32;
        ink.text(
            frame,
            w - side - lw,
            h - side / 2 - (m.tiny * 1.3) as i32,
            label,
            m.tiny,
            theme.muted,
        );
    }
}
pub fn prune(root: &std::path::Path, limit_mb: u32) {
    let mut files = vec![];
    let mut total = 0u64;
    for ns in std::fs::read_dir(root.join("cache"))
        .into_iter()
        .flatten()
        .flatten()
    {
        for kind in std::fs::read_dir(ns.path()).into_iter().flatten().flatten() {
            if matches!(
                kind.file_name().to_str(),
                Some("epubs" | "epub-index" | "epub-source")
            ) {
                continue;
            }
            let mut stack = vec![kind.path()];
            while let Some(path) = stack.pop() {
                if let Ok(entries) = std::fs::read_dir(path) {
                    for e in entries.flatten() {
                        if let Ok(t) = e.file_type() {
                            if t.is_dir() {
                                stack.push(e.path());
                            } else if t.is_file() {
                                if let Ok(m) = e.metadata() {
                                    if e.file_name().to_string_lossy().contains(".tmp-kindlia-")
                                        && m.modified()
                                            .ok()
                                            .and_then(|t| t.elapsed().ok())
                                            .is_some_and(|age| age.as_secs() > 86400)
                                    {
                                        let _ = std::fs::remove_file(e.path());
                                        continue;
                                    }
                                    total += m.len();
                                    files.push((
                                        m.modified().unwrap_or(std::time::UNIX_EPOCH),
                                        m.len(),
                                        e.path(),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    let max = limit_mb.clamp(64, 1024) as u64 * 1024 * 1024;
    files.sort_by_key(|f| f.0);
    for (_, bytes, path) in files {
        if total <= max {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total = total.saturating_sub(bytes);
        }
    }
}
