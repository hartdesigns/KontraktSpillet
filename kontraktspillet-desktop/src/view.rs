//! Kontraktkontoret — al tegning. Alle funktioner modtager &mut App.

use macroquad::prelude::*;

use crate::app::*;
use crate::logic::*;

// ---------- hjælpere til tekst  ----------
fn pick_font(app: &App, weight: u16) -> &Font {
    if weight >= 800 { &app.font800 } else if weight >= 700 { &app.font700 } else { &app.font400 }
}

fn text_at(app: &App, text: &str, x: f32, y: f32, size: u16, color: Color, weight: u16) {
    let font = pick_font(app, weight);
    draw_text_ex(text, x, y, TextParams { font_size: size, color, font: Some(font), ..Default::default() });
}

fn text_center_y(app: &App, text: &str, cy: f32, x_cx: f32, size: f32, color: Color, weight: u16) {
    let font = pick_font(app, weight);
    let w = measure_text(text, Some(font), size as u16, 1.0).width;
    draw_text_ex(text, x_cx - w / 2.0, cy - size / 2.0, TextParams { font_size: size as u16, color, font: Some(font), ..Default::default() });
}

fn text_wrapped_center(app: &App, text: &str, x_cx: f32, y: f32, max_w: f32, size: u16, color: Color, weight: u16) -> f32 {
    let font = pick_font(app, weight);
    let lines = wrap(text, size as f32, max_w, font);
    let mut yy = y;
    for line in &lines {
        let w = measure_text(line, Some(font), size, 1.0).width;
        draw_text_ex(line.as_str(), x_cx - w / 2.0, yy, TextParams { font_size: size, color, font: Some(font), ..Default::default() });
        yy += size as f32 + 6.0;
    }
    yy - y
}

fn wrap(text: &str, size: f32, max_w: f32, font: &Font) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split(' ') {
        let candidate = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
        let w = measure_text(candidate.as_str(), Some(font), size as u16, 1.0).width;
        if w <= max_w { cur = candidate; } else {
            if !cur.is_empty() { lines.push(cur); }
            cur = word.to_string();
        }
    }
    if !cur.is_empty() { lines.push(cur); }
    lines
}

// ---------- rrect  ----------
fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, color: Color) {
    let r = r.min(w / 2.0).min(h / 2.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, color);
    draw_rectangle(x, y + r, w, h - 2.0 * r, color);
    draw_circle(x + r, y + r, r, color);
    draw_circle(x + w - r, y + r, r, color);
    draw_circle(x + r, y + h - r, r, color);
    draw_circle(x + w - r, y + h - r, r, color);
}

fn draw_rrect(x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color, border: Option<Color>, thickness: f32) {
    if let Some(b) = border {
        rrect(x - thickness, y - thickness, w + 2.0 * thickness, h + 2.0 * thickness, r + thickness, b);
    }
    rrect(x, y, w, h, r, fill);
}

fn rrect_shadow(x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color, border: Color, thickness: f32) {
    rrect(x + 5.0, y + 6.0, w, h, r, INK);
    draw_rrect(x, y, w, h, r, fill, Some(border), thickness);
}

// ---------- maling af objekter  ----------
fn draw_note_card_shape(x: f32, y: f32, w: f32, h: f32, r: f32, fill: Color, accent: Color) {
    rrect(x + 4.0, y + 5.0, w, h, r, INK);
    rrect(x, y, w, h, r, fill);
    // accent-stripe
    draw_rectangle(x + 16.0, y + 8.0, w - 32.0, 6.0, accent);
}

fn draw_star(cx: f32, cy: f32, outer_r: f32, inner_r: f32, color: Color) {
    for i in 0..10 {
        let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let r = if i % 2 == 0 { outer_r } else { inner_r };
        let px = cx + r * angle.cos();
        let py = cy + r * angle.sin();
        let next_angle = -std::f32::consts::FRAC_PI_2 + (i + 1) as f32 * std::f32::consts::PI / 5.0;
        let next_r = if (i + 1) % 2 == 0 { outer_r } else { inner_r };
        let nx = cx + next_r * next_angle.cos();
        let ny = cy + next_r * next_angle.sin();
        draw_triangle(vec2(cx, cy), vec2(px, py), vec2(nx, ny), color);
    }
}

pub fn draw_paper_dots() {
    let mut y = 22.0;
    while y < 800.0 {
        let mut x = 22.0;
        while x < 1280.0 {
            if ((x as i32) + (y as i32)) % 72 == 0 {
                draw_circle(x, y, 2.2, DOT);
            }
            x += 36.0;
        }
        y += 36.0;
    }
}

// ---- badge i header  ----
fn draw_header(app: &App) {
    draw_rectangle(0.0, 0.0, 1280.0, 66.0, CARD);
    draw_line(0.0, 66.0, 1280.0, 66.0, 3.0, LINE);

    // dag-badge
    draw_rrect(16.0, 14.0, 148.0, 38.0, 12.0, TEAL, Some(INK), 2.5);
    text_center_y(app, &format!("DAG {} / {}", app.day, MAX_DAY), 33.0, 90.0, 16.0, WHITE, 800);

    // titel
    let title = DAYS[(app.day - 1).min((MAX_DAY - 1) as u32) as usize].title;
    text_at(app, title, 182.0, 22.0, 21, INK, 800);

    // clock
    let pct = app.clock as f32 / DAY_MIN as f32;
    draw_rectangle(500.0, 18.0, 290.0, 30.0, BUTTER_SOFT);
    if pct > 0.0 { draw_rectangle(500.0, 18.0, 290.0 * pct, 30.0, BUTTER); }
    draw_rectangle_lines(500.0, 18.0, 290.0, 30.0, 2.5, INK);
    text_at(app, app.time_text().as_str(), 508.0, 23.0, 17, INK, 800);
    text_at(app, "fri kl. 16", 800.0, 26.0, 13, MUTED, 700);

    // penge + stjerner
    draw_rrect(900.0, 13.0, 190.0, 40.0, 12.0, BUTTER, Some(INK), 2.5);
    text_at(app, format_kr(app.money).as_str(), 918.0, 20.0, 20, INK, 800);
    text_at(app, &format!("★ {}", app.day_stars), 1115.0, 19.0, 22, STAR_GOLD, 800);
}

// ---------- avatar  ----------
fn draw_avatar(app: &App, shape: u8, body: (f32, f32, f32), acc: u8, cx: f32, cy: f32, size: f32) {
    let r = size / 2.0;
    let color = rgb(body);
    let _ = app;
    match shape {
        0 => draw_circle(cx, cy, r, color),
        1 => draw_rrect(cx - r, cy - r, r * 2.0, r * 2.0, 16.0, color, Some(INK), 3.5),
        2 => draw_triangle(vec2(cx - r, cy + r), vec2(cx + r, cy + r), vec2(cx, cy - r), color),
        3 => draw_poly(cx, cy, 6, r, 0.0, color),
        _ => draw_rrect(cx - r, cy - r * 0.72, r * 2.0, r * 1.44, r * 0.7, color, Some(INK), 3.5),
    }
    // øjne
    draw_circle(cx - r * 0.32, cy - r * 0.05, r * 0.09, INK);
    draw_circle(cx + r * 0.32, cy - r * 0.05, r * 0.09, INK);
    // adgang
    match acc {
        0 => { // briller
            draw_line(cx - r * 0.5, cy - r * 0.12, cx + r * 0.5, cy - r * 0.12, 3.5, INK);
            draw_circle(cx - r * 0.32, cy - r * 0.12, r * 0.20, Color::new(1.0, 1.0, 1.0, 0.85));
            draw_circle(cx + r * 0.32, cy - r * 0.12, r * 0.20, Color::new(1.0, 1.0, 1.0, 0.85));
            draw_circle(cx - r * 0.32, cy - r * 0.12, r * 0.08, INK);
            draw_circle(cx + r * 0.32, cy - r * 0.12, r * 0.08, INK);
        }
        1 => { // blomst
            draw_circle(cx + r * 0.84, cy - r * 0.84, r * 0.30, BERRY);
            draw_circle(cx + r * 0.84 - r * 0.18, cy - r * 1.0, r * 0.15, BUTTER);
            draw_circle(cx + r * 0.84 + r * 0.18, cy - r * 1.0, r * 0.15, BUTTER);
        }
        2 => { // sløjfe
            draw_triangle(vec2(cx - r * 0.48, cy - r * 0.76), vec2(cx, cy - r * 0.42), vec2(cx - r * 0.08, cy - r * 0.82), BERRY);
            draw_triangle(vec2(cx + r * 0.48, cy - r * 0.76), vec2(cx, cy - r * 0.42), vec2(cx + r * 0.08, cy - r * 0.82), BERRY);
            draw_circle(cx, cy - r * 0.62, r * 0.14, INK);
        }
        _ => {}
    }
}

fn draw_bo_body(cx: f32, cy: f32, size: f32) {
    let r = size / 2.0;
    // krop
    draw_rrect(cx - r * 0.78, cy + r * 0.72, r * 1.56, r * 2.1, r * 0.5, TEAL, Some(INK), 3.5);
    // hals
    draw_rectangle(cx - r * 0.18, cy + r * 0.52, r * 0.36, r * 0.32, MUTED);
    // hoved
    draw_circle(cx, cy, r, Color::new(1.0, 0.78, 0.45, 1.0));
    // hår
    rrect(cx - r * 0.72, cy - r * 0.98, r * 1.44, r * 0.40, r * 0.18, Color::new(0.92, 0.92, 0.92, 1.0));
    // øjne
    draw_circle(cx - r * 0.28, cy - r * 0.08, r * 0.07, INK);
    draw_circle(cx + r * 0.28, cy - r * 0.08, r * 0.07, INK);
    // briller
    draw_line(cx - r * 0.05, cy - r * 0.08, cx + r * 0.05, cy - r * 0.08, 3.5, INK);
    draw_circle(cx - r * 0.28, cy - r * 0.08, r * 0.26, Color::new(1.0, 1.0, 1.0, 0.30));
    draw_circle(cx + r * 0.28, cy - r * 0.08, r * 0.26, Color::new(1.0, 1.0, 1.0, 0.30));
    // overskæg
    rrect(cx - r * 0.58, cy + r * 0.28, r * 1.16, r * 0.28, r * 0.14, INK);
    // grin
    draw_line(cx - r * 0.20, cy + r * 0.70, cx + r * 0.20, cy + r * 0.70, 3.5, INK);
}

// ---------- taleboble  ----------
fn draw_bubble(app: &App, text: &str, y: f32, font_weight: u16, size: f32, bg: Color, fg: Color) -> f32 {
    let font = pick_font(app, font_weight);
    let lines = wrap(text, size, 468.0, font);
    let line_h = size + 6.0;
    let h = lines.len() as f32 * line_h + 20.0;
    let x = 34.0; let w = 506.0;
    rrect(x, y, w, h, 14.0, bg);
    draw_rrect(x, y, w, h, 14.0, bg, Some(INK), 2.5);
    for (i, line) in lines.iter().enumerate() {
        text_at(app, line.as_str(), x + 14.0, y + 10.0 + i as f32 * line_h, size as u16, fg, font_weight);
    }
    y + h + 9.0
}

// ---- knapper ----
fn draw_button(app: &App, r: Rect2D, label: &str, primary: bool, ready: bool) {
    let (bg, border, tc) = if ready {
        if primary { (BUTTER, INK, INK) } else { (CARD, INK, INK) }
    } else {
        (SOFT_GREY, MUTED, MUTED)
    };
    draw_rrect(r.x, r.y, r.w, r.h, 15.0, bg, Some(border), 3.5);
    text_center_y(app, label, r.cy(), r.cx(), 22.0, tc, 800);
}

fn draw_stamp_button(app: &App, r: Rect2D, label: &str, ready: bool) {
    let (bg, border, tc) = if ready { (BUTTER, INK, INK) } else { (SOFT_GREY, MUTED, MUTED) };
    draw_rrect(r.x, r.y, r.w, r.h, 16.0, bg, Some(border), 3.5);
    text_center_y(app, label, r.cy(), r.cx(), 22.0, tc, 800);
}

// ---- signatur ----
fn draw_signature(app: &App, r: Rect2D) {
    let color = if app.signed { TEAL } else { if !app.talking() { INK } else { LINE } };
    // (16px padgerne ryger allerede i selve rrects)
    draw_rrect(r.x, r.y, r.w, r.h, 12.0, CARD, Some(color), 2.5);
    if app.signed {
        text_center_y(app, "SIGNERET ✓", r.cy(), r.cx(), 19.0, TEAL, 800);
    } else if let Some(t0) = app.signing {
        if let Some(scr) = &app.scribble {
            let _ = t0;
            let progress = ((get_time() - scr.t0) / 1.15) as f32;
            let n = ((progress * scr.pts.len() as f32) as usize).min(scr.pts.len());
            if n > 1 {
                for i in 1..n {
                    let (x1, y1) = scr.pts[i - 1];
                    let (x2, y2) = scr.pts[i];
                    draw_line(r.x + x1, r.y + y1, r.x + x2, r.y + y2, 2.5, INK);
                }
            }
        }
    } else {
        let label = if app.talking() { "Vent på kunden…" } else { "Klik her for at signere ✎" };
        let color = if app.talking() { MUTED } else { INK };
        text_center_y(app, label, r.cy(), r.cx(), 17.0, color, 700);
    }
}

// ---- note-skærm-elementer ----
fn draw_note_line(app: &App, label: &str, value: &str, y: f32) {
    text_at(app, label, 40.0, y, 15, MUTED, 700);
    text_at(app, value, 212.0, y - 3.0, 19, INK, 700);
}

// ==================== titelskærmen  ====================
pub fn draw_title(app: &mut App) {
    let now = get_time();
    for i in 0..26 {
        let x = ((i * 137) % 1120) as f32 + 80.0;
        let y = ((i * 89) % 720) as f32 + 40.0;
        let r = 2.0 + (i % 4) as f32;
        let tw = (now * 0.8 + i as f64).sin() as f32;
        draw_circle(x, y, r, Color::new(1.0, 0.847 * (0.55 + 0.45 * tw), 0.302 * (0.55 + 0.45 * tw), 1.0));
    }
    text_center_y(app, "KONTRAKTKONTORET", 250.0, 640.0, 58.0, INK, 800);
    text_center_y(app, "Et hyggeligt kontorspil — skriv kontrakterne rigtigt", 346.0, 640.0, 21.0, MUTED, 700);
    let bounce = (now * 1.6f64).sin() as f32 * 7.0;
    draw_bo_body(640.0, 470.0 + bounce, 115.0);
    let best_txt = if app.best.day > 0 {
        format!("Rekord: dag {} · {} tjent · {} ★ på en dag", app.best.day, format_kr(app.best.money), app.best.stars)
    } else {
        "Ingen rekord endnu — bliv den første!".to_string()
    };
    text_center_y(app, &best_txt, 632.0, 640.0, 18.0, TEAL, 700);
    let btn = Button { rect: Rect2D { x: 450.0, y: 660.0, w: 380.0, h: 74.0 }, label: "Start spillet".to_string(), action: Action::StartGame, primary: true };
    app.buttons_local.push(btn.clone());
    draw_button(app, btn.rect, "Start spillet", true, true);
    text_center_y(app, "Tip: læs kunden nøje — Kaj hører ikke HELT med", 742.0, 640.0, 15.0, MUTED, 700);
}

// ==================== intro-skærmen  ====================
pub fn draw_intro(app: &mut App) {
    let info = &DAYS[(app.day - 1).min((MAX_DAY - 1) as u32) as usize];
    text_center_y(app, &format!("DAG {} / {}", app.day, MAX_DAY), 165.0, 640.0, 20.0, TEAL, 800);
    text_center_y(app, info.title, 235.0, 640.0, 44.0, INK, 800);
    // kunder-chip
    let info_n = format!("{} kunder denne dag", app.customers.len());
    draw_rrect(432.0, 315.0, 416.0, 52.0, 14.0, CARD, Some(LINE), 2.5);
    text_center_y(app, &info_n, 341.0, 640.0, 19.0, MUTED, 700);
    // tip-kort
    rrect_shadow(340.0, 405.0, 600.0, 150.0, 20.0, CARD, INK, 3.0);
    text_wrapped_center(app, info.tip, 640.0, 445.0, 520.0, 20, MUTED, 700);
    if info.bonus_x > 1 {
        text_center_y(app, "★ DOBBELT BONUS i dag!", 575.0, 640.0, 20.0, BERRY, 800);
    }
    let btn = Button { rect: Rect2D { x: 460.0, y: 610.0, w: 360.0, h: 74.0 }, label: "Start dagen".to_string(), action: Action::StartDay, primary: true };
    app.buttons_local.push(btn.clone());
    draw_button(app, btn.rect, "Start dagen", true, true);
}

// ==================== dagskærmen  ====================
pub fn draw_day(app: &mut App) {
    draw_header(app);
    draw_customer_col(app);
    draw_contract_col(app);
    draw_stamp_bar(app);
    if app.phase != Phase::Office {
        draw_review_overlay(app);
    }
}

fn draw_customer_col(app: &mut App) {
    let c = app.customers[app.idx].clone();
    // kunde-kort
    rrect_shadow(18.0, 76.0, 540.0, 322.0, 18.0, CARD, INK, 3.0);
    draw_avatar(app, c.shape, c.body, c.acc, 288.0, 158.0, 78.0);

    let mut y = 208.0;
    y = draw_bubble(app, &c.hello, y, 400, 16.5, CARD, INK);
    if let Some(ml) = c.math_line.as_ref() {
        y = draw_bubble(app, ml, y, 700, 16.5, BUTTER_SOFT, INK);
    }
    if let Some(tl) = c.typo_line.as_ref() {
        y = draw_bubble(app, tl, y, 700, 16.5, TEAL_SOFT, TEAL);
    }
    let show_closer = !(c.typo_line.is_some() || c.change.is_some());
    if show_closer {
        y = draw_bubble(app, &c.closer, y, 400, 15.5, CARD, MUTED);
    }
    if app.change_shown {
        if let Some(ch) = &c.change {
            y = draw_bubble(app, &ch.line, y, 800, 17.0, BUTTER_SOFT, INK);
        }
    }
    if app.kaj_shown {
        if let Some(kaj) = &c.kaj {
            let line = format!("Kaj: {}", kaj.line);
            y = draw_bubble(app, &line, y, 700, 15.5, TEAL_SOFT, TEAL);
        }
    }
    if let Some(rn) = app.retry_note.as_ref() {
        y = draw_bubble(app, rn, y, 700, 15.0, BERRY_SOFT, BERRY);
    }

    // seddel
    draw_note_card_shape(18.0, 414.0, 540.0, 366.0, 18.0, PAPER_NOTE, BUTTER);
    draw_line(22.0, 474.0, 554.0, 474.0, 2.5, LINE);
    text_at(app, "SEDEL", 40.0, 424.0, 14, MUTED, 800);
    text_at(app, "Kundens seddel", 140.0, 424.0, 14, MUTED, 700);
    text_at(app, c.note_name.as_str(), 40.0, 486.0, 29, INK, 800);
    let mut ny = 546.0;
    draw_note_line(app, "Ydelse", c.service.name(), ny); ny += 42.0;
    draw_note_line(app, "Varighed", c.duration.as_str(), ny); ny += 42.0;
    draw_note_line(app, "Dato", c.date.as_str(), ny); ny += 42.0;
    if let Some(rate) = c.math_rate {
        draw_note_line(app, "Pris pr. uge", &format!("{} kr", rate), ny);
    } else {
        draw_note_line(app, "Pris", &format_kr(c.price), ny);
    }
    // hjertet i hjørnet
    let hx = 18.0 + 540.0 - 56.0;
    let hy = 492.0;
    draw_circle(hx - 7.0, hy, 5.5, BERRY);
    draw_circle(hx + 7.0, hy, 5.5, BERRY);
    draw_triangle(vec2(hx - 13.0, hy + 3.0), vec2(hx + 13.0, hy + 3.0), vec2(hx, hy + 21.0), BERRY);
}

// ==================== kontrakt-kolonne  ====================
fn draw_contract_col(app: &mut App) {
    rrect_shadow(576.0, 76.0, 682.0, 552.0, 18.0, CARD, INK, 3.0);
    text_at(app, "KONTRAKT", 598.0, 90.0, 22, INK, 800);
    text_at(app, format!("#{}-{:02}", app.day, app.idx + 1).as_str(), 810.0, 97.0, 15, MUTED, 700);

    text_at(app, "NAVN", 598.0, 118.0, 12, MUTED, 800);
    let r = name_rect();
    let focused = app.focus == Focus::Name;
    draw_rrect(r.x, r.y, r.w, r.h, 12.0, CARD, Some(if focused { BERRY } else { INK }), 2.5);
    let name_text = if app.form.name.is_empty() { "Skriv navnet her…".to_string() } else { app.form.name.clone() };
    let name_color = if app.form.name.is_empty() { MUTED } else { INK };
    text_at(app, name_text.as_str(), r.x + 16.0, r.y + 14.0, 21, name_color, 700);
    if focused {
        let w = measure_text(name_text.as_str(), Some(&app.font700), 21, 1.0).width;
        let cursor_x = r.x + 16.0 + w + 3.0;
        if (get_time() * 2.0).sin() > -0.3 { draw_line(cursor_x, r.y + 11.0, cursor_x, r.y + r.h - 11.0, 2.5, INK); }
    }

    draw_chip_grid(app);

    // pris
    let is_math = app.customers[app.idx].math_rate.is_some();
    let price_label = if is_math {
        format!("SAMLET PRIS  ({} kr × antal uger)", app.customers[app.idx].math_rate.unwrap_or(0))
    } else { "PRIS".to_string() };
    text_at(app, price_label.as_str(), 598.0, 510.0, 12, MUTED, 800);
    let pr = price_rect();
    let p_focus = app.focus == Focus::Price;
    draw_rrect(pr.x, pr.y, pr.w, pr.h, 12.0, CARD, Some(if p_focus { BERRY } else { INK }), 2.5);
    let price_text = app.form.price.map(|p| p.to_string()).unwrap_or_else(|| "0".to_string());
    let price_color = if app.form.price.is_none() { MUTED } else { INK };
    text_at(app, price_text.as_str(), pr.x + 16.0, pr.y + 13.0, 23, price_color, 800);
    text_at(app, "kr", pr.x + pr.w - 46.0, pr.y + 19.0, 18, MUTED, 700);
    if p_focus {
        let w = measure_text(price_text.as_str(), Some(&app.font800), 23, 1.0).width;
        let cursor_x = pr.x + 16.0 + w + 3.0;
        if (get_time() * 2.0).sin() > -0.3 { draw_line(cursor_x, pr.y + 11.0, cursor_x, pr.y + pr.h - 11.0, 2.5, INK); }
    }

    let sr = signature_rect();
    draw_signature(app, sr);
}

fn draw_chip_grid(app: &mut App) {
    let chip_w = 205.0;
    let chip_h = 36.0;
    let gap = 10.0;
    let xs = [598.0, 598.0 + chip_w + gap, 598.0 + 2.0 * (chip_w + gap)];
    let mut y = 188.0;

    // Ydelse
    text_at(app, "YDELSE", 598.0, y, 12, MUTED, 800);
    y += 19.0;
    for (i, svc) in Service::ALL.iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let x = xs[col];
        let yy = y + row as f32 * (chip_h + 6.0);
        let r = Rect2D { x, y: yy, w: chip_w, h: chip_h };
        let selected = app.form.service == Some(*svc);
        draw_chip(app, r, svc.name(), selected, rgb(svc.color()));
        app.buttons_local.push(Button { rect: r, label: svc.name().to_string(), action: Action::NoopService(*svc), primary: false });
    }
    y += 2.0 * (chip_h + 6.0) + 7.0;

    // Varighed
    text_at(app, "VARIGHED", 598.0, y, 12, MUTED, 800);
    y += 19.0;
    let is_math = app.customers[app.idx].math_rate.is_some();
    let durations: Vec<&str> = if is_math { WEEK_DURATIONS.to_vec() } else { DURATIONS.to_vec() };
    for (i, &d) in durations.iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let x = xs[col];
        let yy = y + row as f32 * (chip_h + 6.0);
        let r = Rect2D { x, y: yy, w: chip_w, h: chip_h };
        let selected = app.form.duration.as_deref() == Some(d);
        draw_chip(app, r, d, selected, TEAL);
        app.buttons_local.push(Button { rect: r, label: d.to_string(), action: Action::NoopDuration(d.to_string()), primary: false });
    }
    y += 2.0 * (chip_h + 6.0) + 7.0;

    // Dato
    text_at(app, "STARTDATO", 598.0, y, 12, MUTED, 800);
    y += 19.0;
    for (i, &d) in DATES.iter().enumerate() {
        let col = i % 3;
        let row = i / 3;
        let x = xs[col];
        let yy = y + row as f32 * (chip_h + 6.0);
        let r = Rect2D { x, y: yy, w: chip_w, h: chip_h };
        let selected = app.form.date.as_deref() == Some(d);
        draw_chip(app, r, d, selected, BERRY);
        app.buttons_local.push(Button { rect: r, label: d.to_string(), action: Action::NoopDate(d.to_string()), primary: false });
    }
}

fn draw_chip(app: &App, r: Rect2D, label: &str, selected: bool, accent: Color) {
    let bg = if selected { accent } else { CARD };
    let fg = if selected { CARD } else { INK };
    let border = if selected { INK } else { LINE };
    draw_rrect(r.x, r.y, r.w, r.h, 12.0, bg, Some(border), 2.5);
    text_center_y(app, label, r.cy(), r.cx(), 16.0, fg, 700);
}

fn draw_stamp_bar(app: &mut App) {
    let r = Rect2D { x: 576.0, y: 646.0, w: 682.0, h: 62.0 };
    let ready = app.stamp_ready();
    let btn = Button { rect: r, label: "STEMPEL KONTRAKTEN".to_string(), action: Action::Stamp, primary: true };
    app.buttons_local.push(btn.clone());
    draw_stamp_button(app, r, "STEMPEL KONTRAKTEN", ready);
    let hint = app.stamp_hint();
    let color = if ready { TEAL } else { MUTED };
    text_center_y(app, &hint, 729.0, 917.0, 15.0, color, 700);
}

// ==================== review / verdict  ====================
fn draw_review_overlay(app: &mut App) {
    draw_rectangle(0.0, 0.0, 1280.0, 800.0, DARK_OVERLAY);
    let v = app.verdict.as_ref().unwrap().clone();
    let card = Rect2D { x: 330.0, y: 105.0, w: 620.0, h: 590.0 };
    rrect_shadow(card.x, card.y, card.w, card.h, 20.0, CARD, INK, 3.5);

    if app.phase == Phase::Review {
        let step = app.rev_step.min(4);
        let line = THINK_LINES[step];
        draw_bo_body(640.0, 295.0, 92.0);
        // taleboble
        draw_rrect(405.0, 410.0, 470.0, 76.0, 16.0, CARD, Some(INK), 3.0);
        text_center_y(app, line, 448.0, 640.0, 19.0, INK, 700);
        // faser
        for i in 0..5 {
            let sx = 405.0 + i as f32 * 97.0;
            let filled = i as usize <= app.rev_step;
            draw_rrect(sx, 518.0, 62.0, 16.0, 6.0, if filled { TEAL } else { SOFT_GREY }, Some(INK), 2.0);
        }
        text_center_y(app, "Chef Bo tænker…", 560.0, 640.0, 16.0, MUTED, 700);
    } else {
        // verdict
        for i in 0..3 {
            let on = i < v.stars as usize;
            let cx = 640.0 - 56.0 + i as f32 * 42.0;
            let cy = 168.0;
            if on { draw_star(cx, cy, 18.0, 8.0, STAR_GOLD); } else { draw_star(cx, cy, 18.0, 8.0, SOFT_GREY); }
        }
        let stamp_txt = if v.ok { "GODKENDT" } else { "RETUR" };
        let stamp_c = if v.ok { TEAL } else { BERRY };
        draw_rrect(440.0, 208.0, 400.0, 74.0, 16.0, CARD, Some(stamp_c), 5.0);
        text_center_y(app, stamp_txt, 245.0, 640.0, 32.0, stamp_c, 800);

        // rækker
        let mut y = 310.0;
        for f in ["name", "service", "duration", "date", "price"] {
            let bad = v.wrong.contains(&f.to_string());
            let val = app.form.display(f);
            let label = match f { "name" => "Navn", "service" => "Ydelse", "duration" => "Varighed", "date" => "Dato", _ => "Pris" };
            text_at(app, label, 400.0, y, 15, MUTED, 800);
            text_at(app, val.as_str(), 500.0, y, 19, INK, 700);
            let (mark, mc) = if bad { ("✗", BAD_RED) } else { ("✓", OK_GREEN) };
            text_at(app, mark, 880.0, y - 2.0, 21, mc, 800);
            y += 38.0;
        }
        text_wrapped_center(app, &format!("“{}”", v.remark), 640.0, 492.0, 470.0, 18, MUTED, 700);

        if !v.is_final {
            app.buttons_local.push(Button { rect: Rect2D { x: 425.0, y: 600.0, w: 220.0, h: 56.0 }, label: "Ret kontrakten".to_string(), action: Action::Retry, primary: false });
            draw_button(app, Rect2D { x: 425.0, y: 600.0, w: 220.0, h: 56.0 }, "Ret kontrakten", false, true);
        }
        let next_label = if app.idx + 1 >= app.customers.len() { "Afslut dagen" } else { "Næste kunde" };
        app.buttons_local.push(Button { rect: Rect2D { x: 675.0, y: 600.0, w: 220.0, h: 56.0 }, label: next_label.to_string(), action: Action::NextCustomer, primary: true });
        draw_button(app, Rect2D { x: 675.0, y: 600.0, w: 220.0, h: 56.0 }, next_label, true, true);
    }
}

// ==================== dag-resultat  ====================
pub fn draw_day_result(app: &mut App) {
    draw_header(app);
    let card = Rect2D { x: 250.0, y: 100.0, w: 780.0, h: 580.0 };
    rrect_shadow(card.x, card.y, card.w, card.h, 20.0, CARD, INK, 3.5);
    text_center_y(app, if app.passed { "DAGEN ER GENNEMFØRT!" } else { "DAGEN FULGTE STILFØLT" }, 170.0, 640.0, 34.0, if app.passed { TEAL } else { BERRY }, 800);
    text_center_y(app, &format!("Dag {} · {} stjerner", app.day, app.day_stars), 235.0, 640.0, 25.0, INK, 800);

    let mut y = 292.0;
    for r in &app.results {
        let txt = if r.missed {
            format!("{} — nåede ikke at få plads", r.navn)
        } else if r.ok {
            format!("{} — {}", r.navn, "★".repeat(r.stars as usize))
        } else {
            format!("{} — ingen stjerner", r.navn)
        };
        let color = if r.missed { MUTED } else if r.ok { TEAL } else { BERRY };
        text_at(app, txt.as_str(), 340.0, y, 18, color, 700);
        y += 37.0;
    }
    if app.early_bonus > 0 {
        text_at(app, &format!("God tid: +{} tidlig bonus", format_kr(app.early_bonus)), 340.0, y, 19, STAR_GOLD, 800);
        y += 37.0;
    }
    text_center_y(app, &format!("I alt: {} · {} ★ · {} stempler", format_kr(app.money), app.total_stars, app.contracts_done), 560.0, 640.0, 20.0, MUTED, 700);

    let label = if app.day >= MAX_DAY { "Se resultat" } else { "Næste dag" };
    let btn = Button { rect: Rect2D { x: 460.0, y: 620.0, w: 360.0, h: 72.0 }, label: label.to_string(), action: Action::NextDay, primary: true };
    app.buttons_local.push(btn.clone());
    draw_button(app, btn.rect, label, true, true);
}

// ==================== finale  ====================
pub fn draw_finale(app: &mut App) {
    clear_background(PAPER);
    draw_paper_dots();
    for i in 0..42 {
        let x = ((i * 101) % 1160) as f32 + 60.0;
        let y = ((i * 73) % 720) as f32 + 40.0;
        let col = [BERRY, TEAL, BUTTER, STAR_GOLD][i % 4];
        let sz = 5.0 + (i % 3) as f32 * 4.0;
        draw_circle(x, y, sz, col);
    }
    text_center_y(app, "KONTRAKTKONTORET", 220.0, 640.0, 52.0, INK, 800);
    text_center_y(app, "ER AFVIKLET!", 300.0, 640.0, 58.0, TEAL, 800);
    text_center_y(app, "Du har overlevet alle arbejdsdage", 370.0, 640.0, 20.0, MUTED, 700);
    text_center_y(app, &format!("{} i alt", format_kr(app.total_money)), 480.0, 640.0, 32.0, INK, 800);
    text_center_y(app, &format!("{} ★ · {} kontrakter stemplet", app.total_stars, app.contracts_done), 530.0, 640.0, 20.0, MUTED, 700);
    let r = Rect2D { x: 410.0, y: 615.0, w: 460.0, h: 68.0 };
    let btn = Button { rect: r, label: "Spil igen".to_string(), action: Action::Replay, primary: true };
    app.buttons_local.push(btn.clone());
    draw_button(app, r, "Spil igen", true, true);
}

// ==================== hint toast  ====================
pub fn draw_hint_toast(app: &App, text: &str) {
    let w = 640.0;
    let x = 640.0 - w / 2.0;
    let y = 714.0;
    draw_rrect(x, y, w, 44.0, 14.0, CARD, Some(BERRY), 2.5);
    text_center_y(app, text, y + 22.0, 640.0, 17.0, BERRY, 700);
}

// ==================== geometri  ====================
pub fn name_rect() -> Rect2D { Rect2D { x: 598.0, y: 130.0, w: 642.0, h: 50.0 } }
pub fn price_rect() -> Rect2D { Rect2D { x: 598.0, y: 526.0, w: 642.0, h: 42.0 } }
pub fn signature_rect() -> Rect2D { Rect2D { x: 598.0, y: 572.0, w: 642.0, h: 52.0 } }
