#![cfg_attr(any(), allow(moonlight_through_the_window))]
#![cfg_attr(any(), allow(the_stillness_of_existence))]
#![cfg_attr(any(), allow(beauty_in_simple_things))]
#![cfg_attr(any(), deny(unnecessary_noise))]
#![cfg_attr(any(), forbid(disturbing_inner_peace))]

mod theme;

use alloc::{format, vec::Vec};

use crate::{
    boot::{BootManager, StorageManager},
    firmware,
    graphics::{FrameBuffer, Rect},
    input::InputEvent,
    ui::{ElementId, Ui, UiResult},
};

use super::{
    countdown::CountdownText,
    error::{RuntimeError, RuntimeResult},
    events::{self, BootEvent},
};

const NAVIGATION: &str = "ARROWS: NAVIGATE - ENTER: SELECT";

const CAPACITY: usize = 32;

struct MenuPage<'a, 'g> {
    ui: Ui<'a, 'g, CAPACITY>,

    buttons: Vec<ElementId>,

    footer: ElementId,

    width: u32,

    selected: Option<usize>,
}

impl<'a, 'g> MenuPage<'a, 'g> {
    fn new(
        framebuffer: &'a mut FrameBuffer<'g>,
        manager: &BootManager,
        storage: &StorageManager,
    ) -> UiResult<Self> {
        let width = framebuffer.width() as u32;

        let height = framebuffer.height() as u32;

        let viewport = Rect::new(
            (width / 8) as i32,
            (height / 8) as i32,
            width - width / 4,
            height - height / 4,
        );

        let rows = theme::rows(viewport.height)
            .min(CAPACITY - 6)
            .min(manager.entries().len());

        if rows == 0 {
            return Err(uefi::Status::UNSUPPORTED);
        }

        let mut ui = Ui::new(framebuffer, theme::BACKGROUND)?;

        ui.set_viewport(viewport);

        let panel = ui.panel(ui.root())?;

        ui.style(panel, theme::panel)?;

        let title = ui.label(panel, "SIOS Bootloader")?;

        ui.style(title, theme::title)?;

        let info = format!(
            "UEFI: {} volumes / {} devices / {} GPT",
            storage.volume_count(),
            storage.block_device_count(),
            storage.gpt_disk_count(),
        );

        let subtitle = ui.label(panel, &info)?;

        ui.style(subtitle, theme::subtitle)?;

        let list = ui.list(panel)?;

        ui.style(list, theme::list)?;

        let mut buttons = Vec::new();

        buttons
            .try_reserve_exact(rows)
            .map_err(|_| uefi::Status::OUT_OF_RESOURCES)?;

        for _ in 0..rows {
            buttons.push(ui.button(list, "")?);
        }

        let footer = ui.label(panel, "")?;

        ui.style(footer, theme::footer)?;

        Ok(Self {
            ui,
            buttons,
            footer,

            width: viewport.width,

            selected: None,
        })
    }

    fn show(&mut self, manager: &BootManager, footer: &str) -> UiResult<()> {
        let selected = manager.selected_index();

        if self.selected != Some(selected) {
            let rows = self.buttons.len();

            let first = selected / rows * rows;

            let previous = self.selected.filter(|&old| old / rows == selected / rows);

            for (i, &id) in self.buttons.iter().enumerate() {
                let index = first + i;

                if previous.is_some_and(|old| index != old && index != selected) {
                    continue;
                }

                let entry = manager.entries().get(index);

                self.ui.set_visible(id, entry.is_some())?;

                if let Some(entry) = entry {
                    self.ui.set_text(id, entry.name())?;

                    self.ui.set_enabled(id, entry.is_enabled())?;

                    self.ui.style(id, |style| {
                        theme::button(style, index == selected, entry.name(), self.width)
                    })?;
                }
            }

            self.selected = Some(selected);
        }

        self.ui.set_text(self.footer, footer)?;

        self.ui.present()
    }
}

fn interact(
    manager: &mut BootManager,

    timeout: &mut u16,
    message: &mut &str,

    mut draw: impl FnMut(&BootManager, &str) -> RuntimeResult<()>,
) -> RuntimeResult<()> {
    let mut countdown = CountdownText::new();

    loop {
        let footer = if *timeout != 0 {
            countdown.render(manager.timeout_panel(), *timeout)?
        } else if !message.is_empty() {
            *message
        } else {
            NAVIGATION
        };

        draw(manager, footer)?;

        let event = events::__sios_uefi_wait(*timeout, |remaining| {
            *timeout = remaining;

            draw(
                manager,
                countdown.render(manager.timeout_panel(), remaining)?,
            )
        })?;

        match event {
            BootEvent::Expired => {
                crate::boot::x86_64::serial::write_line(format_args!(
                    "[BOOT] Autoboot entry ID={}",
                    manager.selected_entry().id().value(),
                ));

                return Ok(());
            }

            BootEvent::Input(input) => {
                *timeout = 0;

                *message = "";

                match input {
                    InputEvent::Up => {
                        manager.select_previous();
                    }

                    InputEvent::Down => {
                        manager.select_next();
                    }

                    InputEvent::Cancel => {}

                    InputEvent::Confirm => {
                        return Ok(());
                    }
                }
            }
        }
    }
}

pub(super) fn run(
    manager: &mut BootManager,
    storage: &StorageManager,

    mut timeout: u16,
    mut message: &str,
) -> RuntimeResult<()> {
    if !cfg!(feature = "force-tui") {
        let result = firmware::with_graphics(|framebuffer| {
            let mut page = match MenuPage::new(framebuffer, manager, storage) {
                Ok(page) => page,

                Err(error) => {
                    crate::boot::x86_64::serial::write_line(format_args!("[VIDEO] {error:?}",));

                    return None;
                }
            };

            let mut failed = false;

            let result = interact(manager, &mut timeout, &mut message, |manager, footer| {
                page.show(manager, footer).map_err(|error| {
                    crate::boot::x86_64::serial::write_line(format_args!("[VIDEO] {error:?}",));

                    failed = true;

                    RuntimeError::aborted("Menu rendering failed")
                })
            });

            if failed { None } else { Some(result) }
        });

        if let Some(result) = result {
            return result;
        }
    }

    crate::boot::x86_64::serial::write_line(format_args!("[VIDEO] TUI"));

    super::tui::with_panel(|| {
        let mut first_frame = true;

        interact(manager, &mut timeout, &mut message, |manager, footer| {
            let result = super::tui::draw(manager, footer, first_frame);

            first_frame = false;

            result
        })
    })
}
