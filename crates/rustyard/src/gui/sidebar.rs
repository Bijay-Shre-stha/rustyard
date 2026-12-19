use super::*;
use iced::widget::column;

impl Rustyard {
    pub(super) fn sidebar(&self) -> Element<'_, Message> {
        let updates = self.updates().len() + usize::from(self.own_release().is_some());
        let nav = |label: &'static str, page: Page, extra: Option<Element<'static, Message>>| {
            let active = self.page == page && self.detail.is_none();
            let mut r = row![
                text(label)
                    .size(14.5)
                    .font(if active { style::SEMIBOLD } else { style::UI })
                    .width(FILL)
            ]
            .spacing(10)
            .align_y(Alignment::Center);
            if let Some(e) = extra {
                r = r.push(e);
            }
            button(r)
                .width(FILL)
                .padding([9, 12])
                .style(style::nav(active))
                .on_press(Message::Nav(page))
        };
        let installed = (!self.receipts.is_empty()).then(|| faint(self.receipts.len().to_string()).size(12).into());
        let pending = (updates > 0).then(|| {
            container(text(updates.to_string()).size(11.5).font(style::SEMIBOLD))
                .padding([1, 7])
                .style(style::count)
                .into()
        });
        let brand = row![logo(30.0), text("rustyard").size(24).font(style::SERIF)]
            .spacing(10)
            .align_y(Alignment::Center);
        let items = container(
            column![
                container(brand).padding([4, 6]),
                Space::new().height(22),
                nav("Discover", Page::Discover, None),
                nav("Installed", Page::Installed, installed),
                nav("Updates", Page::Updates, pending),
                nav("Oxidize", Page::Oxidize, None),
                nav("Settings", Page::Settings, None),
                Space::new().height(FILL),
                button(
                    column![
                        text("Oxidize your app").size(13.5).font(style::SEMIBOLD),
                        muted("Port it to Rust and list it here").size(12.5),
                    ]
                    .spacing(3)
                )
                .width(FILL)
                .padding([12, 12])
                .style(style::promo(self.page == Page::Port && self.detail.is_none()))
                .on_press(Message::Nav(Page::Port)),
                Space::new().height(14),
                container(faint(format!("{} apps · {}", self.index.apps.len(), self.sync_status)).size(11))
                    .padding([0, 6]),
            ]
            .spacing(2),
        )
        .padding(iced::Padding {
            top: 14.0,
            right: 14.0,
            bottom: 20.0,
            left: 14.0,
        })
        .height(FILL);
        container(column![chrome::strip(false), items])
            .width(SIDEBAR)
            .height(FILL)
            .style(style::sidebar)
            .into()
    }
}
