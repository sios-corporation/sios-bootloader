use alloc::{format, string::String};

use uefi::{
    CString16, cstr16,
    proto::console::text::{Color, Color::*, Output},
    system,
};

use crate::boot::BootManager;

use super::error::{RuntimeError, RuntimeResult};

pub(super) fn with_panel(run: impl FnOnce() -> RuntimeResult<()>) -> RuntimeResult<()> {
    let visible = system::with_stdout(|output| {
        let old = output.cursor_visible();

        let _ = output.enable_cursor(false);

        old
    });

    let result = run();

    system::with_stdout(|output| {
        let _ = output.set_color(LightGray, Black);

        let _ = output.set_cursor_position(0, 0);

        let _ = output.enable_cursor(visible);
    });

    result
}

struct Panel<'a> {
    out: &'a mut Output,

    x: usize,
    y: usize,

    w: usize,
}

impl Panel<'_> {
    fn put(
        &mut self,

        col: usize,
        row: usize,

        text: &str,

        foreground: Color,
        background: Color,
    ) -> RuntimeResult<()> {
        let text =
            CString16::try_from(text).map_err(|_| RuntimeError::invalid("Invalid TUI text"))?;

        self.out
            .set_color(foreground, background)
            .and_then(|_| self.out.set_cursor_position(self.x + col, self.y + row))
            .and_then(|_| self.out.output_string_lossy(&text))
            .map_err(|error| RuntimeError::new("TUI output", error.status()))
    }

    fn line(
        &mut self,

        row: usize,
        text: &str,

        foreground: Color,
        background: Color,
    ) -> RuntimeResult<()> {
        let width = self.w - 8;

        let clean: String = text
            .chars()
            .take(width)
            .map(|character| {
                if character.is_ascii_graphic() || character == ' ' {
                    character
                } else {
                    '?'
                }
            })
            .collect();

        self.put(
            2,
            row,
            &format!("  {clean:<width$}  "),
            foreground,
            background,
        )
    }
}

fn panel(
    title: &str,
    tag: &str,

    height: usize,

    first_frame: bool,

    body: impl Fn(&mut Panel) -> RuntimeResult<()>,
) -> RuntimeResult<()> {
    system::with_stdout(|output| {
        let mode = output
            .current_mode()
            .ok()
            .flatten()
            .ok_or_else(|| RuntimeError::aborted("No text mode"))?;

        let mut columns = mode.columns();

        let mut rows = mode.rows();

        if option_env!("SIOS_QEMU_VC").is_some() {
            columns = columns.min(271);
            rows = rows.min(52);
        }

        if columns > 80 && output.set_cursor_position(columns - 2, 0).is_err() {
            columns = 80;
        }

        if rows > 25 && output.set_cursor_position(0, rows - 2).is_err() {
            rows = 25;
        }

        if columns < 58 || rows < height + 1 {
            return Err(RuntimeError::aborted("Console too small"));
        }

        let width = (columns - 2).min(68);

        let mut panel = Panel {
            out: output,

            x: (columns - width) / 2,
            y: (rows - height) / 2,

            w: width,
        };

        if first_frame {
            let _ = panel.out.set_color(LightGray, Black);

            panel
                .out
                .clear()
                .map_err(|error| RuntimeError::new("TUI clear", error.status()))?;

            let unicode = panel.out.test_string(cstr16!("┌┐└┘│─")).unwrap_or(false);

            let (top_left, top_right, bottom_left, bottom_right, vertical, horizontal) = if unicode
            {
                ("┌", "┐", "└", "┘", "│", "─")
            } else {
                ("+", "+", "+", "+", "|", "-")
            };

            let rule = horizontal.repeat(width - 2);

            panel.put(
                0,
                0,
                &format!("{top_left}{rule}{top_right}"),
                LightMagenta,
                Black,
            )?;

            panel.put(
                0,
                height - 1,
                &format!("{bottom_left}{rule}{bottom_right}"),
                LightMagenta,
                Black,
            )?;

            for row in 1..height - 1 {
                panel.put(0, row, vertical, LightMagenta, Black)?;

                panel.put(width - 1, row, vertical, LightMagenta, Black)?;
            }

            panel.line(1, "SIOS", White, Magenta)?;

            panel.put(10, 1, title, White, Magenta)?;

            panel.put(width - 4 - tag.len(), 1, tag, LightCyan, Magenta)?;

            panel.put(
                3,
                height - 4,
                &horizontal.repeat(width - 6),
                DarkGray,
                Black,
            )?;
        }

        body(&mut panel)
    })
}

pub(super) fn draw(manager: &BootManager, footer: &str, first_frame: bool) -> RuntimeResult<()> {
    let entries = manager.entries();

    let selected = manager.selected_index();

    let count = entries.len().clamp(1, 9);

    let start = selected / count * count;

    let height = count + 9;

    panel("BOOTLOADER", "UEFI", height, first_frame, |panel| {
        panel.line(
            3,
            &format!(
                "Select operating system     {:02} / {:02}",
                selected + 1,
                entries.len(),
            ),
            LightCyan,
            Black,
        )?;

        for index in 0..count {
            let entry_index = start + index;

            if let Some(entry) = entries.get(entry_index) {
                let (prefix, foreground, background) = if entry_index == selected {
                    (">", White, Magenta)
                } else if entry.is_enabled() {
                    (" ", LightGray, Black)
                } else {
                    ("x", DarkGray, Black)
                };

                panel.line(
                    5 + index,
                    &format!("{prefix}  {:02}    {}", entry_index + 1, entry.name(),),
                    foreground,
                    background,
                )?;
            } else {
                panel.line(5 + index, "", White, Black)?;
            }
        }

        let info = if footer.starts_with("ARROWS:") {
            "Ready"
        } else {
            footer
        };

        panel.line(height - 3, info, LightCyan, Black)?;

        panel.line(
            height - 2,
            "UP / DOWN   Navigate      ENTER   Boot",
            LightGray,
            Black,
        )
    })
}
