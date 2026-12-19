use super::*;
use iced::widget::column;

impl Rustyard {
    /// The single Install / Update / Open control for an application.
    pub(super) fn action<'a>(&'a self, app: &'a App) -> Element<'a, Message> {
        let id = app.id().to_string();
        if let Some(state) = self.busy_label(app.id()) {
            return muted(state).size(13).into();
        }
        if app.manifest.kind != Kind::Application {
            return badge(app.manifest.kind.label(), Tone::Neutral);
        }
        if self.receipt(&id).is_some() {
            if self.updates().iter().any(|u| u.id == id) {
                return button(text("Update").size(13))
                    .padding([6, 14])
                    .style(style::primary)
                    .on_press(Message::Install(vec![id], Intent::Update))
                    .into();
            }
            return button(text("Open").size(13))
                .padding([6, 14])
                .style(style::secondary)
                .on_press(Message::Launch(id))
                .into();
        }
        let available = app.supports(self.host.platform.os) || matches!(self.plans.get(&id), Some(Ok(_)));
        if !available {
            return faint(format!("Not for {}", self.host.platform.os.label()))
                .size(12)
                .into();
        }
        button(text("Install").size(13).font(style::SEMIBOLD))
            .padding([6, 16])
            .style(style::secondary)
            .on_press(Message::Install(vec![id], Intent::Copy))
            .into()
    }

    pub(super) fn platforms<'a>(&'a self, app: &'a App) -> Element<'a, Message> {
        let here = self.host.platform.os;
        let mut r = row![].spacing(8);
        for os in Os::ALL {
            let label = os.label();
            r = r.push(if app.supports(os) {
                if os == here {
                    text(label).size(11).style(|t: &Theme| text::Style {
                        color: Some(style::accent(t)),
                    })
                } else {
                    muted(label).size(11)
                }
            } else {
                faint(label).size(11)
            });
        }
        r.into()
    }

    pub(super) fn card<'a>(&'a self, app: &'a App, replaces: Option<(String, Relation)>) -> Element<'a, Message> {
        let replaces = replaces.or_else(|| {
            app.manifest
                .alternatives_to
                .first()
                .map(|a| (self.index.incumbent_name(a.name()).to_string(), a.relation()))
        });
        let mut title = row![text(app.manifest.name.clone()).size(15).font(style::BOLD)]
            .spacing(8)
            .align_y(Alignment::Center);
        if let Some((name, rel)) = replaces {
            title = title.push(
                muted(match rel {
                    Relation::Direct => format!("replaces {name}"),
                    Relation::Partial => format!("alternative to {name}"),
                })
                .size(12),
            );
        }
        if app.unofficial().is_some() {
            title = title.push(pill("Unofficial", Tone::Warn));
        }
        if app.partial_rust() {
            title = title.push(partly_rust(app));
        }
        if app.new_project() {
            title = title.push(pill("New project", Tone::Warn));
        }
        if self.receipt(app.id()).is_some() {
            title = title.push(badge("Installed", Tone::Patina));
        }
        let mut desc = app.description().to_string();
        if desc.chars().count() > 140 {
            desc = desc.chars().take(139).collect::<String>() + "…";
        }
        // Platforms and versions are left to the app's page.
        let info = row![
            self.tile(app.id(), &app.manifest.name, 40.0),
            column![title, muted(desc).size(13)].spacing(3).width(FILL)
        ]
        .spacing(14)
        .align_y(Alignment::Center);
        // The whole row opens the app; the action button inside takes its
        // own clicks first.
        button(
            row![info, self.stars(app.meta.stars), self.action(app)]
                .spacing(20)
                .align_y(Alignment::Center),
        )
        .padding([12, 8])
        .width(FILL)
        .style(style::row)
        .on_press(Message::Open(app.id().to_string()))
        .into()
    }

    pub(super) fn stars<'a>(&self, n: u64) -> Element<'a, Message> {
        let theme = self.theme();
        rich_text![
            span::<(), _>("★ ").color(style::accent(&theme)),
            span(short_number(n)).color(style::muted(&theme))
        ]
        .size(12)
        .into()
    }

    pub(super) fn local_swaps(&self) -> Option<Element<'_, Message>> {
        let os = self.host.platform.os;
        let found: Vec<(&str, &App, Relation, bool)> = self
            .found
            .as_ref()?
            .iter()
            .filter_map(|f| {
                f.alternatives.iter().find_map(|(id, rel, note)| {
                    let app = self.index.app(id)?;
                    (app.manifest.kind == Kind::Application && app.supports(os)).then_some((
                        f.incumbent.as_str(),
                        app,
                        *rel,
                        note.is_some(),
                    ))
                })
            })
            .collect();
        if found.is_empty() {
            return None;
        }
        // One card per app, however many of the tools here it stands in for
        // (ripgrep for grep, ag and ack). Like Replace, a card shows the
        // direct matches when there are any.
        let mut entries: Vec<(String, &App, Relation, bool)> = Vec::new();
        for (_, app, ..) in &found {
            if entries.iter().any(|(_, a, ..)| a.id() == app.id()) {
                continue;
            }
            let mine: Vec<_> = found.iter().filter(|(_, a, ..)| a.id() == app.id()).collect();
            let rel = if mine.iter().any(|(_, _, r, _)| *r == Relation::Direct) {
                Relation::Direct
            } else {
                Relation::Partial
            };
            let mine: Vec<_> = mine.into_iter().filter(|(_, _, r, _)| *r == rel).collect();
            let names = mine.iter().map(|(inc, ..)| *inc).collect::<Vec<_>>().join(", ");
            entries.push((names, *app, rel, mine.iter().any(|(.., caveat)| *caveat)));
        }
        let todo: Vec<String> = entries
            .iter()
            // Partial ones, and those with a caveat, deserve a look one by one.
            .filter(|(_, a, rel, caveat)| *rel == Relation::Direct && !caveat && self.replaceable(a))
            .map(|(_, a, ..)| a.id().to_string())
            .filter(|id| self.receipt(id).is_none() && !self.busy.contains_key(id.as_str()))
            .collect();
        // eza and lsd both stand in for ls: the first keeps it, and the other
        // is left for the user to replace or install on its own.
        let todo = takeover::one_owner(todo.into_iter().map(|id| {
            let names = self.old_names(&id);
            (id, names)
        }));
        let n = todo.len();
        // Say exactly what the button takes over, in the names typed today.
        let mut swaps: Vec<String> = todo
            .iter()
            .filter_map(|id| {
                let app = self.index.app(id)?;
                Some(format!(
                    "{} \u{2192} {}",
                    self.old_names(id).join(", "),
                    app.manifest.name
                ))
            })
            .collect();
        swaps.sort_by_key(|s| s.to_lowercase());
        const LISTED: usize = 6;
        let mut why = swaps.iter().take(LISTED).cloned().collect::<Vec<_>>().join("\n");
        if swaps.len() > LISTED {
            why.push_str(&format!("\nand {} more", swaps.len() - LISTED));
        }
        if entries.len() > n {
            why.push_str("\n\nThe rest work differently or come with a note, so they are replaced one at a time.");
        }
        // Three rows of two here; the full list is on Oxidize.
        let shown = 6.min(entries.len());
        let mut head = row![
            column![
                group_title("On this computer"),
                muted(format!("{} tools you use have a Rust alternative.", found.len())).size(13)
            ]
            .spacing(4)
            .width(FILL)
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        if entries.len() > shown {
            head = head.push(
                button(
                    text(format!("See all {}", found.len()))
                        .size(13.5)
                        .font(style::SEMIBOLD),
                )
                .padding([7, 6])
                .style(style::link)
                .on_press(Message::Nav(Page::Oxidize)),
            );
        }
        if n > 0 {
            head = head.push(
                tooltip(
                    button(text(format!("Replace all ({n})")).size(13).font(style::SEMIBOLD))
                        .padding([7, 16])
                        .style(style::primary)
                        .on_press(Message::Install(todo, Intent::Replace)),
                    container(text(why).size(12))
                        .padding([7, 10])
                        .max_width(320)
                        .style(style::hint),
                    tooltip::Position::Bottom,
                )
                .gap(6)
                .snap_within_viewport(true),
            );
        }
        let mut rows = Vec::new();
        for (inc, app, rel, _) in &entries[..shown] {
            let app: &App = app;
            let id = app.id().to_string();
            let control: Element<'_, Message> = if let Some(state) = self.busy_label(app.id()) {
                muted(state).size(12).into()
            } else if self.receipt(&id).is_some_and(|r| !r.replaces.is_empty()) {
                badge("Replaced", Tone::Patina)
            } else if !self.replaceable(app) && self.receipt(&id).is_some() {
                badge("Installed", Tone::Patina)
            } else if !self.replaceable(app) {
                // A windowed program has no name in the terminal to take over.
                button(text("Install").size(12).font(style::SEMIBOLD))
                    .padding([5, 10])
                    .style(style::secondary)
                    .on_press(Message::Install(vec![id.clone()], Intent::Copy))
                    .into()
            } else {
                // Soft, not orange: a filled button on every card drowns
                // out "Replace all", the one primary action of this section.
                tooltip(
                    button(text("Replace").size(12).font(style::SEMIBOLD))
                        .padding([5, 10])
                        .style(style::secondary)
                        .on_press(Message::Install(vec![id.clone()], Intent::Replace)),
                    container(text(format!("Takes over {}", self.old_names(&id).join(", "))).size(12))
                        .padding([7, 10])
                        .style(style::hint),
                    tooltip::Position::Top,
                )
                .gap(6)
                .into()
            };
            rows.push(self.swap_row(inc, app, *rel, Some(control)));
        }
        Some(column![head, swap_grid(rows)].spacing(16).into())
    }

    /// Featured swaps: what people replace most, each a shortcut to the
    /// alternative's page.
    pub(super) fn swaps(&self) -> Element<'_, Message> {
        let mut rows = Vec::new();
        for id in FEATURED {
            let Some(inc) = self.index.incumbent(id) else { continue };
            let Some((app, rel, _)) = self
                .index
                .alternatives_for(inc)
                .into_iter()
                .find(|(a, ..)| !a.partial_rust())
            else {
                continue;
            };
            rows.push(self.swap_row(&inc.name, app, rel, None));
        }
        swap_grid(rows)
    }

    /// "grep → ripgrep ● Direct replacement": one row that opens the app;
    /// a control at its end takes its own clicks first.
    fn swap_row<'a>(
        &'a self,
        old: &str,
        app: &'a App,
        rel: Relation,
        control: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let line = row![
            muted(old.to_string()).size(13).font(style::MONO),
            faint("\u{2192}").size(13),
            self.tile(app.id(), &app.manifest.name, 28.0),
            text(app.manifest.name.clone()).size(15).font(style::SEMIBOLD),
            relation(rel),
            Space::new().width(FILL),
        ]
        .push(control)
        .spacing(10)
        .align_y(Alignment::Center);
        button(line)
            .padding([10, 6])
            .width(FILL)
            .style(style::row)
            .on_press(Message::Open(app.id().to_string()))
            .into()
    }

    pub(super) fn discover(&self) -> Element<'_, Message> {
        let hits = search::search(&self.index, &self.query, Some(self.host.platform.os));
        let search_box = text_input("Search for software you use: VS Code, grep, tmux…", &self.query)
            .on_input(Message::Query)
            .padding([15, 18])
            .size(16)
            .style(style::search);
        let rust = style::accent(&self.theme());
        let mut col = column![
            Space::new().height(14),
            rich_text![
                span::<(), _>("There’s a "),
                span("Rust").color(rust),
                span(" alternative for that."),
            ]
            .size(40)
            .line_height(1.1)
            .font(style::SERIF),
            Space::new().height(8),
            search_box,
        ]
        .spacing(10);
        if self.query.is_empty() {
            col = col.push(self.own_update_row().map(panel));
        }
        if self.start_menu == Some(Own::Missing) && !self.config.start_menu_answered && self.query.is_empty() {
            col = col.push(panel(
                row![
                    muted("Add Rustyard to the Start menu, so you can search for it?")
                        .size(13)
                        .width(FILL),
                    button(text("Not now").size(13))
                        .padding([6, 14])
                        .style(style::secondary)
                        .on_press(Message::SkipStartMenu),
                    button(text("Add").size(13).font(style::SEMIBOLD))
                        .padding([6, 14])
                        .style(style::primary)
                        .on_press(Message::StartMenu(true)),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            ));
        }
        if self.query.is_empty() {
            col = col.push(Space::new().height(28));
            col = match self.local_swaps() {
                Some(local) => col.push(local),
                None => col.push(group_title("Popular swaps")).push(self.swaps()),
            };
        }
        let count = hits.len();
        let header = if self.query.is_empty() {
            group_title(&format!("All applications · {count}"))
        } else if hits.is_empty() {
            muted(format!(
                "Nothing found for “{}”. Try what the software does, like “search” or “terminal”.",
                self.query
            ))
            .size(13)
        } else {
            group_title(&format!("{count} results for “{}”", self.query))
        };
        col = col.push(Space::new().height(28)).push(header);
        let mut cards = column![rule()];
        for h in hits.into_iter().take(self.shown) {
            cards = cards.push(self.card(h.app, h.replaces)).push(rule());
        }
        col = col.push(cards);
        if count > self.shown {
            col = col.push(
                container(
                    button(text(format!("Show all {count}")).size(13))
                        .padding([7, 16])
                        .style(style::secondary)
                        .on_press(Message::More),
                )
                .center_x(FILL)
                .padding([8, 0]),
            );
        }
        col.into()
    }

    pub(super) fn detail_view<'a>(&'a self, id: &'a str) -> Element<'a, Message> {
        let back = button(text("← Back").size(13.5))
            .style(style::quiet)
            .padding([5, 8])
            .on_press(Message::Back);
        let Some(app) = self.index.app(id) else {
            return column![back, muted("This application is no longer in the registry.")]
                .spacing(16)
                .into();
        };
        let receipt = self.receipt(id);
        let wide = |label: String, primary: bool| {
            button(
                text(label)
                    .size(14)
                    .font(if primary { style::SEMIBOLD } else { style::UI })
                    .width(FILL)
                    .align_x(Alignment::Center),
            )
            .width(FILL)
            .padding([9, 16])
            .style(if primary { style::primary } else { style::secondary })
        };
        let mut actions = column![].spacing(8).width(200).align_x(Alignment::Center);
        let offer = !self.busy.contains_key(id)
            && app.manifest.kind == Kind::Application
            && app.supports(self.host.platform.os)
            && self.replaceable(app);
        if offer {
            actions = actions.push(
                wide(format!("Replace {}", self.old_names(id).join(", ")), true)
                    .on_press(Message::Install(vec![id.into()], Intent::Replace)),
            );
        }
        actions = actions.push(if offer && receipt.is_none() {
            wide("Install copy".into(), false)
                .on_press(Message::Install(vec![id.into()], Intent::Copy))
                .into()
        } else {
            self.action(app)
        });
        if receipt.is_some() {
            if self.updates().iter().any(|u| u.id == id) {
                actions = actions.push(wide("Open".into(), false).on_press(Message::Launch(id.into())));
            }
            if !self.busy.contains_key(id) {
                actions = actions.push(
                    button(text("Uninstall").size(13.5).width(FILL).align_x(Alignment::Center))
                        .width(FILL)
                        .padding([7, 16])
                        .style(style::danger)
                        .on_press(Message::AskUninstall(id.into())),
                );
            }
        }
        actions = actions.push(
            wide(star_label("★ Star on GitHub", app.meta.stars), false)
                .on_press(Message::Url(app.manifest.repository.clone())),
        );
        if let Some(h) = &app.meta.homepage {
            actions = actions.push(wide("Website".into(), false).on_press(Message::Url(h.clone())));
        }

        let mut kind_row = row![badge(app.manifest.kind.label(), Tone::Neutral)]
            .spacing(6)
            .align_y(Alignment::Center);
        if let Some(c) = &app.manifest.category {
            kind_row = kind_row.push(faint("·").size(12));
            kind_row = kind_row.push(badge(capitalize(c), Tone::Neutral));
        }
        if app.meta.archived {
            kind_row = kind_row.push(badge("Archived", Tone::Warn));
        }
        if app.unofficial().is_some() {
            kind_row = kind_row.push(pill("Unofficial", Tone::Warn));
        }
        if app.partial_rust() {
            kind_row = kind_row.push(partly_rust(app));
        }
        if app.new_project() {
            kind_row = kind_row.push(pill("New project", Tone::Warn));
        }
        let mut about = column![
            text(app.manifest.name.clone()).size(40).font(style::SERIF),
            kind_row,
            muted(app.description()).size(15)
        ]
        .spacing(8)
        .width(FILL);
        if let Some(note) = app.unofficial_note() {
            about = about.push(badge(note, Tone::Warn));
        }
        if let Some(note) = app.partial_rust_note() {
            about = about.push(
                container(text(note).size(13))
                    .padding([6, 10])
                    .style(style::tint(Tone::Rust)),
            );
        }
        if let Some(note) = app.new_project_note() {
            about = about.push(
                container(text(note).size(13))
                    .padding([6, 10])
                    .style(style::tint(Tone::Warn)),
            );
        }
        // Someone who has it is the most likely to star it.
        if receipt.is_some() {
            about = about.push(
                row![
                    faint(format!(
                        "Using {}? A star on GitHub tells its developers it helped.",
                        app.manifest.name
                    ))
                    .size(12),
                    button(text("Star it").size(12))
                        .padding(0)
                        .style(style::link)
                        .on_press(Message::Url(app.manifest.repository.clone())),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
                .wrap(),
            );
        }
        let header = row![self.tile(app.id(), &app.manifest.name, 80.0), about, actions]
            .spacing(22)
            .align_y(Alignment::Start);

        let mut fact_rows: Vec<Element<'a, Message>> = Vec::new();
        let mut fact = |k: &'static str, v: Element<'a, Message>| {
            fact_rows.push(
                row![faint(k).size(12.5).width(130), v]
                    .spacing(8)
                    .align_y(Alignment::Center)
                    .padding([9, 2])
                    .into(),
            );
        };
        fact(
            "Latest version",
            text(
                app.meta
                    .latest_version
                    .as_deref()
                    .map(version::display)
                    .unwrap_or("–")
                    .to_string(),
            )
            .size(13.5)
            .into(),
        );
        fact(
            "Installed",
            text(
                receipt
                    .map(|r| match &r.method {
                        Method::Package { manager, .. } => format!("With {}", manager.label()),
                        _ => version::display(&r.version).to_string(),
                    })
                    .unwrap_or_else(|| "No".into()),
            )
            .size(13.5)
            .into(),
        );
        fact(
            "Rust share",
            text(format!("{}% of the code", app.meta.rust_percent))
                .size(13.5)
                .into(),
        );
        fact("GitHub stars", text(short_number(app.meta.stars)).size(13.5).into());
        fact(
            "License",
            text(app.meta.license.clone().unwrap_or_else(|| "–".into()))
                .size(13.5)
                .into(),
        );
        fact(
            "Source code",
            button(text(app.manifest.repository.trim_start_matches("https://").to_string()).size(13.5))
                .padding(0)
                .style(style::link)
                .on_press(Message::Url(app.manifest.repository.clone()))
                .into(),
        );
        fact(
            "Last activity",
            text(
                app.meta
                    .pushed_at
                    .as_deref()
                    .map(|d| d.get(..10).unwrap_or(d))
                    .unwrap_or("–")
                    .to_string(),
            )
            .size(13.5)
            .into(),
        );
        fact("Platforms", self.platforms(app));
        let managers = app.manifest.managers();
        if !managers.is_empty() {
            let (here, other): (Vec<Manager>, Vec<Manager>) = managers.into_iter().partition(|m| self.host.has(*m));
            let names = |v: Vec<Manager>| v.iter().map(|m| m.label()).collect::<Vec<_>>().join(", ");
            let mut line = row![].spacing(8).align_y(Alignment::Center);
            if !here.is_empty() {
                line = line
                    .push(text(names(here)).size(13.5))
                    .push(badge("On this computer", Tone::Patina));
            }
            if !other.is_empty() {
                line = line.push(muted(names(other)).size(13.5));
            }
            fact("Package managers", line.wrap().into());
        }

        let mut facts = column![rule()];
        for r in fact_rows {
            facts = facts.push(r).push(rule());
        }

        let mut replaces = column![rule()];
        if app.manifest.alternatives_to.is_empty() {
            replaces = replaces
                .push(container(muted("No mapping listed.").size(13.5)).padding([12, 2]))
                .push(rule());
        }
        for alt in &app.manifest.alternatives_to {
            let mut c = column![
                row![
                    text(self.index.incumbent_name(alt.name()).to_string())
                        .size(16)
                        .font(style::SEMIBOLD)
                        .width(FILL),
                    relation(alt.relation())
                ]
                .spacing(12)
                .align_y(Alignment::Center)
            ]
            .spacing(4);
            if let Some(n) = alt.notes() {
                c = c.push(muted(n.to_string()).size(13.5));
            }
            replaces = replaces.push(container(c).padding([13, 2])).push(rule());
        }

        let mut col = column![
            back,
            header,
            receipt.filter(|r| !r.replaces.is_empty()).map(|r| self.replaced(r)),
            Space::new().height(8),
            row![
                column![label("Replaces"), replaces].spacing(10).width(FILL),
                column![label("Details"), facts].spacing(10).width(FILL),
            ]
            .spacing(40),
        ]
        .spacing(20);

        let tech_toggle = button(
            text(if self.show_tech {
                "Hide technical details"
            } else {
                "Show technical details"
            })
            .size(13),
        )
        .style(style::link)
        .padding(0)
        .on_press(Message::ToggleTech);
        col = col.push(tech_toggle);
        if self.show_tech {
            col = col.push(self.technical(app, receipt));
        }
        col.push(
            faint("Rustyard checks where software comes from, not what it does. Being open source or written in Rust does not make software safe.")
                .size(11),
        )
        .into()
    }

    pub(super) fn technical<'a>(&'a self, app: &'a App, receipt: Option<&'a Receipt>) -> Element<'a, Message> {
        let mono = |s: String| text(s).size(12).font(style::MONO);
        let mut c = column![].spacing(4);
        match self.plans.get(app.id()) {
            None => c = c.push(muted("Working out how to install on this computer…").size(12)),
            Some(Err(e)) => c = c.push(mono(format!("install: {e}"))),
            Some(Ok(p)) => {
                c = c.push(mono(format!("method:       {}", p.method_label())));
                match &p.action {
                    Action::Download {
                        url, file_name, size, ..
                    } => {
                        c = c.push(mono(format!("asset:        {file_name} ({size} bytes)")));
                        c = c.push(mono(format!("source:       {url}")));
                    }
                    Action::Package { .. } => {
                        c = c.push(mono(format!("command:      {}", p.command().unwrap_or_default())));
                    }
                }
                c = c.push(mono(format!("verification: {}", p.verification.label())));
                for n in &p.notes {
                    c = c.push(mono(format!("note:         {n}")));
                }
            }
        }
        c = c.push(mono(format!("platform:     {}", self.host.platform)));
        if let Some(cr) = &app.meta.crate_name {
            c = c.push(mono(format!("crate:        {cr}")));
        }
        if let Some(r) = receipt {
            c = c.push(mono(format!("installed as: {}", r.method.label())));
            c = c.push(mono(format!("verified:     {}", r.verification.label())));
            for f in r.files.iter().chain(&r.executables) {
                c = c.push(mono(format!("owns:         {}", f.display())));
            }
        }
        container(c).padding(14).width(FILL).style(style::code).into()
    }
}

/// Swap rows in two columns, a hairline under each.
fn swap_grid<'a>(rows: Vec<Element<'a, Message>>) -> Element<'a, Message> {
    let mut grid = column![rule()];
    let mut rows = rows.into_iter().peekable();
    while let Some(left) = rows.next() {
        let cell = |e: Element<'a, Message>| column![e, rule()].width(FILL);
        let right: Element<'a, Message> = match rows.next() {
            Some(r) => cell(r).into(),
            None => Space::new().width(FILL).into(),
        };
        grid = grid.push(row![cell(left), right].spacing(32));
    }
    grid.into()
}
