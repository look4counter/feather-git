use crate::{
    context_menu::{self, MenuItem},
    theme::*,
};
use gpui::{prelude::*, *};
use std::{cell::Cell, rc::Rc};

type Execute = Rc<dyn Fn(&mut Window, &mut App)>;
type Select = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Main action and option selection are separate interactions.
#[derive(IntoElement)]
pub struct SplitButton {
    id: ElementId,
    label: SharedString,
    icon: AnyElement,
    options: Vec<SharedString>,
    selected: usize,
    enabled: bool,
    appearance_enabled: Option<bool>,
    busy: bool,
    commit_count: Option<usize>,
    execute: Option<Execute>,
    select: Option<Select>,
}
impl SplitButton {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl IntoElement,
        options: Vec<SharedString>,
        selected: usize,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: icon.into_any_element(),
            options,
            selected,
            enabled: true,
            appearance_enabled: None,
            busy: false,
            commit_count: None,
            execute: None,
            select: None,
        }
    }
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
    pub fn appearance_enabled(mut self, enabled: bool) -> Self {
        self.appearance_enabled = Some(enabled);
        self
    }
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    pub fn commit_count(mut self, count: Option<usize>) -> Self {
        self.commit_count = count;
        self
    }
    pub fn on_execute(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.execute = Some(Rc::new(action));
        self
    }
    pub fn on_select(mut self, select: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(select));
        self
    }
}
impl RenderOnce for SplitButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let enabled = self.enabled && !self.busy;
        let appearance_enabled = self.appearance_enabled.unwrap_or(self.enabled) && !self.busy;
        let can_execute = enabled && self.execute.is_some();
        let can_select = enabled
            && self.select.is_some()
            && !self.options.is_empty()
            && self.selected < self.options.len();
        let anchor = Rc::new(Cell::new(None::<Bounds<Pixels>>));
        let painted_anchor = anchor.clone();
        let execute = self.execute;
        let select = self.select;
        let options = self.options;
        let selected = self.selected;
        div()
            .id(self.id)
            .relative()
            .h(px(52.))
            .flex()
            .items_center()
            .rounded_md()
            .overflow_hidden()
            .text_color(rgb(TEXT))
            .when(!appearance_enabled, |button| button.opacity(0.45))
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, _, _| painted_anchor.set(Some(bounds)),
                )
                .absolute()
                .top_0()
                .left_0()
                .size_full(),
            )
            .child(
                toolbar_action("split-button-execute", self.label, self.icon, can_execute)
                    .when_some(self.commit_count, |button, count| {
                        button.child(commit_count_badge(count))
                    })
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        if can_execute && let Some(execute) = &execute {
                            execute(window, cx);
                        }
                    }),
            )
            .child(
                div()
                    .id("split-button-options")
                    .h_full()
                    .w(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .border_l_1()
                    .border_color(rgb(LINE))
                    .when(can_select, |button| {
                        button.cursor_pointer().hover(|style| style.bg(rgb(LINE)))
                    })
                    .child("▾")
                    .on_click(move |event: &ClickEvent, window, cx| {
                        cx.stop_propagation();
                        if !can_select {
                            return;
                        }
                        let items = options
                            .iter()
                            .enumerate()
                            .map(|(index, label)| {
                                let select = select.clone();
                                MenuItem::new(label.clone(), "", true, move |window, cx| {
                                    if let Some(select) = &select {
                                        select(index, window, cx);
                                    }
                                })
                                .checked(index == selected)
                            })
                            .collect();
                        context_menu::open(
                            anchor
                                .get()
                                .map_or(event.position(), |bounds| bounds.bottom_left()),
                            items,
                            window,
                            cx,
                        );
                    }),
            )
    }
}

pub fn pull_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let mut path = PathBuilder::stroke(px(1.7));
            let p = |x, y| bounds.origin + point(px(x), px(y));
            path.move_to(p(10., 1.));
            path.line_to(p(10., 12.));
            path.move_to(p(5., 7.));
            path.line_to(p(10., 12.));
            path.line_to(p(15., 7.));
            path.move_to(p(2., 12.));
            path.line_to(p(2., 18.));
            path.line_to(p(18., 18.));
            path.line_to(p(18., 12.));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(TEXT));
            }
        },
    )
    .size(px(20.))
    .flex_shrink_0()
}

pub fn toolbar_action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon: impl IntoElement,
    enabled: bool,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .h(px(52.))
        .w(px(56.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1()
        .when(enabled, |button| {
            button.cursor_pointer().hover(|style| style.bg(rgb(LINE)))
        })
        .child(icon)
        .child(
            div()
                .text_size(px(12.))
                .line_height(px(16.))
                .child(label.into()),
        )
}

fn compact_commit_count(count: usize) -> String {
    if count < 1000 {
        return count.to_string();
    }
    let thousands = count / 1000;
    let tenths = count % 1000 / 100;
    if tenths == 0 {
        format!("{thousands}K")
    } else {
        format!("{thousands}.{tenths}K")
    }
}

pub fn commit_count_badge(count: usize) -> Div {
    div()
        .absolute()
        .top(px(2.))
        .right(px(2.))
        .px(px(3.))
        .rounded_md()
        .bg(rgb(SELECTED))
        .text_color(rgb(TEXT))
        .text_size(px(10.))
        .line_height(px(13.))
        .child(compact_commit_count(count))
}

pub fn commit_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let mut path = PathBuilder::stroke(px(1.7));
            let p = |x, y| bounds.origin + point(px(x), px(y));
            path.move_to(p(1., 10.));
            path.line_to(p(6., 10.));
            path.move_to(p(14., 10.));
            path.line_to(p(19., 10.));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(TEXT));
            }
            window.paint_quad(quad(
                Bounds::new(p(6., 6.), size(px(8.), px(8.))),
                px(4.),
                rgba(0),
                px(1.7),
                rgb(TEXT),
                Default::default(),
            ));
        },
    )
    .size(px(20.))
    .flex_shrink_0()
}

pub fn push_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let p = |x, y| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(1.7));
            path.move_to(p(10., 16.));
            path.line_to(p(10., 3.));
            path.move_to(p(5., 8.));
            path.line_to(p(10., 3.));
            path.line_to(p(15., 8.));
            path.move_to(p(3., 14.));
            path.line_to(p(3., 19.));
            path.line_to(p(17., 19.));
            path.line_to(p(17., 14.));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(TEXT));
            }
        },
    )
    .size(px(20.))
    .flex_shrink_0()
}
pub fn branch_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let p = |x, y| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(1.7));
            path.move_to(p(5., 5.));
            path.line_to(p(5., 15.));
            path.move_to(p(5., 13.));
            path.line_to(p(15., 8.));
            path.line_to(p(15., 5.));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(TEXT));
            }
            for (x, y) in [(3., 1.), (3., 15.), (13., 1.)] {
                window.paint_quad(quad(
                    Bounds::new(p(x, y), size(px(4.), px(4.))),
                    px(2.),
                    rgb(PANEL),
                    px(1.5),
                    rgb(TEXT),
                    Default::default(),
                ));
            }
        },
    )
    .size(px(20.))
    .flex_shrink_0()
}

pub fn stash_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let p = |x, y| bounds.origin + point(px(x), px(y));
            let mut path = PathBuilder::stroke(px(1.7));
            path.move_to(p(10., 1.));
            path.line_to(p(10., 11.));
            path.move_to(p(6., 7.));
            path.line_to(p(10., 11.));
            path.line_to(p(14., 7.));
            path.move_to(p(2., 10.));
            path.line_to(p(2., 18.));
            path.line_to(p(18., 18.));
            path.line_to(p(18., 10.));
            path.move_to(p(2., 13.));
            path.line_to(p(7., 13.));
            path.line_to(p(8., 15.));
            path.line_to(p(12., 15.));
            path.line_to(p(13., 13.));
            path.line_to(p(18., 13.));
            if let Ok(path) = path.build() {
                window.paint_path(path, rgb(TEXT));
            }
        },
    )
    .size(px(20.))
    .flex_shrink_0()
}

#[cfg(test)]
mod tests {
    use super::compact_commit_count;

    #[test]
    fn compact_commit_count_formats_thousands() {
        for (count, expected) in [
            (0, "0"),
            (999, "999"),
            (1000, "1K"),
            (1500, "1.5K"),
            (12000, "12K"),
        ] {
            assert_eq!(compact_commit_count(count), expected);
        }
    }
}
