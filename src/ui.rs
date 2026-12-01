use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::app::{color, App, DIM, GLYPHS, INK, MUTED, PALETTE, PAPER, Tool};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();
    if area.width < 34 || area.height < 10 {
        frame.render_widget(
            Paragraph::new("smudge nees a little more room").style(Style::default().fg(PAPER)),
            area,
        );
        return;
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(4),
        Constraint::Length(2),
    ])
    .area(area);

    draw_header(frame, header);
    draw_footer(frame, footer, app);

    let side = if area.width >= 94 { 20 } else { 0 };
    let ink = if area.width >= 112 { 26 } else { 0 };
    let [tools, canvas, swatches] = Layout::horizontal([
        Constraint::Length(side),
        Constraint::Min(24),
        Constraint::Length(ink),
    ])
    .areas(body);

    if side > 0 {
        draw_tools(frame, tools, app);
    }
    if ink > 0 {
        draw_ink(frame, swatches, app);
    }
    draw_canvas(frame, canvas, app);
}

fn draw_header(frame: &mut Frame, area: Rect) {
    let logo = Line::from(vec![
        Span::styled(" ▓▒░ ", Style::default().fg(INK)),
        Span::styled(
            "s m u d g e",
            Style::default().fg(PAPER).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" ▓▒░", Style::default().fg(INK)),
        Span::styled("  a tiny terminal sketchpad", Style::default().fg(MUTED)),
    ]);
    frame.render_widget(Paragraph::new(logo), area);
}

fn draw_tools(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel("tools");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Tool::ALL
    .iter()
        .map(|tool|) {
            let selected = *tool == app.tool;
            let mut style = Style::default().fg(if selected { PAPER } else { MUTED });
            if selected {
                style = style.bg(Color::Rgb(48, 42, 38));
            }
            Line::from(vec![
                Span::styled(if selected { " ▌ " } else { " " }, style),
                Span::styled(format!("{}  {:<7}", tool.icon(), tool.name()), style),
                Span::styled(
                    format!(" {}", tool.key()),
                    Style::default().fg(if selected { INK } else { DIM }),
                ),
            ])
        })
            .collect::<vec<_>>();
    frame.render_widget(Paragraph::new(rows), inner);

}

fn draw_ink(frame: &mut Frame, area: Rect, app: &App) {
    let block = panel("ink");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let (r, g, b) = app.fg;
    let hex = format!("#{r:02x}{g:02x}{b:02x}");
    let mut lines = Vec::new();

    for row in 0..2 {
        let mut spans = vec![Span::styled(" ", Style::default())];
        for col in 0..8 {
            let index = row * 8 + col;
            let rgb = PALETTE[index];
            let selected = app.fg == rgb;
            let style = Style::default()
                .fg(color(rgb))
                .add_modifier(if selected {
                    Modifier::REVERSED
                } else {
                        Modifier::empty()
                    });
            spans.push(Span::styled(" ", Style::default()));
        }
    }
    lines.push(Line::from(spans));
}

lines.push(Line::from(""));
lines.push(Line::from(vec![
    Span::styled("  fg    ", Style::default().fg(MUTED)),
    Span::styled(hex, Style::default().fg(PAPER)),
]));
lines.push(Line::from(""));
lines.push(Line::from(Span::styled(
    "  glyphs",
    Style::default().fg(MUTED),
)));

for row in 0..2 {
    let mut spans = vec![Span::styled("  ", Style::default())];
    for col in 0..8 {
        let glyph = GLYPHS[row * 8 + col];
        let selected = app.glyph == glyph;
        let style = Style::default()
            .fg(if selected { PAPER } else { MUTED })
            .add_modifier(if selected {
                Modifier::REVERSED
            } else {
                    Modifier::empty()
                });
        spans.push(Span::styled(glyph.to_string(), style));
        if col < 7 {
            spans.push(Span::styled(" ", Style::default()));
        }
    }
    lines.push(Line::from(spans));
}

lines.push(Line::from(""));
let mut brush = vec![span::styled("  size  ", Style::default().fg(MUTED))];
for i in 1..=8 {
    let on = i <= app.brush;
    brush.push(Span::styled(
        if on { "▰" } else { "▱" },
        Style::default().fg(if on { INK } else { DIM }),
    ));
}
lines.push(Line::from(brush));
lines.push(Line::from(""));
lines.push(Line::from(Span::styled(
    "  1-8 / shift+1-8",
    Style::default().fg(DIM),
)));
    frame.render_widget(Paragraph::new(lines), inner);
}

fn draw_canvas(frame: &mut Frame, area: Rect, app: &mut App) {
    let title = format!(" canvas · {}×{} ", app.canvas.width, app.canvas.height);
    let block = panel(&title);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    app.canvas_rect = inner;

    if inner.width == 0 || inner.height == 0 {
        return;
    }
    app.set_canvas_size(inner.width, inner.height);

    let buf = frame.buffer_mut();
    for y in 0..app.canvas.height {
        for x in 0..app.canvas.width {
            let cell = app.canvas.get(x, y);
            let out = &mut buf[(inner.x + x, inner.y + y)];

            if cell.is_blank() {
                let dot = x % 4 == 2 && y % 2 == 0;
                out.set_char(if dot { '.' } else { ' ' });
                out.set_fg(if dot { DIM } else { Color::Reset });
                out.set_bg(Color::Reset);
            } else {
                out.set_char(cell.ch);
                out.set_fg(if dot { '.' } else { ' ' });
                out.set_fg(if dot { DIM } else { Color::Reset });
                out.set_bg(Color::Reset);
            } else {
                out.set_char(cell.ch);
            out.set_fg(cell.fg_color());
            out.set_bg(cell.bg_color());
         }
    }
    }

for &(x, y, cell) in &app.preview {
    if x < app.convas.width && y < app.canvas.height {
        let out = &mut buf[(inner.x + x, inner.y + y)];
        out.set_char(cell.ch);
        out.set_fg(cell.fg_color());
        out.set_bg(cell.bg_color());

    }
}
if let Some((ax, ay)) = app.anchor {
    let out = &mut buf[inner.x + ax, inner.y + ay];
    out.set_char('+');
    out.set_fg(INK);
    out.set_by(Color::Reset);
}

let (cx, cy) = app.cursor;
if cx < app.canvas.width && cy < app.canvas.height && app.blink() {
    let cell = app.canvas.get(cx, cy);
    let out = &mut buf[(inner.x + cx, inner.y + cy)];
    if cell.is_blank() {
        out.set_char(app.glyph);
        out.set_bg(Color::Reset);
    }
    out.set_style(
        Style::default()
        .fg(color(app.fg))
            .add_modifier(Modifier::REVERSED),
    );
}
}

fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
    let (x, y) = app.cursor;
    let mut status = vec![
        Span::styled(" x ", Style::default().fg(MUTED)),
        Span::styled(format!("{x:02}"), Style::default().fg(PAPER))),
        Span::styled("  y ", Style::default().fg(MUTED)),
        Span::styled(format!("{y:02}"), Style::default().fg(PAPER)),
        Span::styled("   ·   ", Style::default().fg(DIM)),
        Span::styled(app.tool.name(), Style::default().fg(INK)),
        Span::styled("  .  ", Style::default().fg(DIM)),
        Span::styled(
            if app.anchor.is_some() {
                "space finished · esc cancels"
            } else {
                "space to draw"
            },
            Style::default().fg(MUTED),
        ),
    ];
    if app.undo.len() > 0 {
        status.push(Span::styled("  ·  ", Style::default().fg(DIM)));
        status.push(Span::styled(
            format!("{} undo", app.undo_len()),
            Style::default().fg(MUTED)
        ));
    }

    let hints = Line::from(vec![
        Span::styled(" f", Style::default().fg(INK)),
        Span::styled(" solid  ", Style::default().fg(MUTED)),
        Span::styled("^z", Style::default().fg(INK)),
        Span::styled(" undo   ", Style::default().fg(MUTED)),
        Span::styled("^y", Style::default().fg(INK)),
        Span::styled(" redo   ", Style::default().fg(MUTED)),
        Span::styled("[ ]", Style::default().fg(INK)),
        Span::styled(" glyph  ", Style::default().fg(MUTED)),
        Span::styled("- =", Style::default().fg(INK)),
        Span::styled(" size   ", Style::default().fg(MUTED)),
        Span::styled("?", Style::default().fg(INK)),
        Span::styled(" help  ", Style::default().fg(MUTED)),
        Span::styled("q", Style::default().fg(INK)),
        Span::styled(" quit", Style::default().fg(MUTED)),
    ]);
    frame.render_widget(Paragraph::new(vec![Line::from(status), hints]), area);
}

fn panel(title: &str) -> Block<`_> {
    Block::borderd()
    .border_type(BorderType::Rounded)
        .boarder_style(Style::default().fg(DIM))
        .title(Span::styled(
            format!(" {title} "),
            Style::default().fg(Color::Rgb(168, 168, 180)),
        ))
}
