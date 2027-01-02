//! Calendar popup under the clock: a month grid where days with Taskwarrior
//! tasks due get a dot, and the selected day's tasks below it (today also lists
//! overdue ones, after its own). Read-only.
//!
//! Opens from the clock or `amane ipc call toggle-calendar`; closes like the
//! other popups. Months: the arrows, the mouse wheel over the grid, or (after
//! clicking into the popup) Left/Right or y/e (the Graphite movement keys).
//! The Today button (there while another day or month is shown) or Home goes back.
//!
//! Rectangles need explicit heights in Amane, so every block returns its
//! height and the window is exactly as tall as they are (as in cc.rs).

use amane::{
    Center, Color, Column, Horizontal, Justify, Key, Keyboard, Layer, LayerWindow, Margin, Monitor,
    Padding, Parent, Rectangle, Row, Service, Start, Text, Vertical, Widget, children,
};

use crate::date::{self, Date};
use crate::parse::Task;
use crate::services::calendar::{self, Calendar};
use crate::state::{self, Menu, Menus};
use crate::theme::{self, cal, edge};
use crate::{hover, ui, wheel};

/// Weeks in the grid: always six, so the popup doesn't change height between months.
const WEEKS: usize = 6;

/// A piece of the popup and its height.
type Block = (Box<dyn Widget>, f32);

pub fn view(monitor: &Monitor) -> LayerWindow {
    let monitor = monitor.name.as_str();
    // top right under the clock, where the control center opens too (only one
    // popup is open at a time); the closed popup keeps the same spot
    let margin = Margin {
        top: theme::POPUP_GAP,
        right: theme::EDGE,
        bottom: 0,
        left: 0,
    };
    if !Menus::read().is_open(Menu::Calendar, monitor) || !Calendar::read().ready {
        return ui::closed_popup("amane-cal", Vertical::Top, Horizontal::Right, margin);
    }

    let calendar = Calendar::read();
    let blocks = vec![
        header(monitor, &calendar),
        weekdays(),
        grid(monitor, &calendar),
        separator(),
        day_title(calendar.selected, calendar.today),
        task_list(&calendar),
    ];
    drop(calendar);

    let content = blocks.iter().map(|(_, height)| height).sum::<f32>()
        + cal::SECTION_GAP * blocks.len().saturating_sub(1) as f32;
    let height = content + 2.0 * (theme::POPUP_MARGIN + theme::POPUP_BORDER + cal::PAD);
    let column: Vec<Box<dyn Widget>> = blocks.into_iter().map(|(block, _)| block).collect();

    LayerWindow::new()
        .width(cal::WIDTH)
        .height(height)
        .align_vertical(Vertical::Top)
        .align_horizontal(Horizontal::Right)
        .margin(margin)
        .layer(Layer::Overlay)
        // keys only after a click into the popup, never a grab (see menus.rs)
        .keyboard(Keyboard::OnDemand)
        .on_key(on_key)
        .visible(true) // closed returned early (ui::closed_popup)
        .namespace("amane-cal")
        .child(ui::popup_box(
            cal::PAD,
            cal::PANEL_RADIUS,
            Column::new(column).gap(cal::SECTION_GAP),
        ))
}

fn on_key(key: Key) {
    match key {
        Key::Escape => state::close(),
        Key::Left | Key::Character('y') => calendar::step_month(-1),
        Key::Right | Key::Character('e') => calendar::step_month(1),
        Key::Home => calendar::show_today(),
        _ => {}
    }
}

/// `December 2026   Today  ‹ ›`: arrows step a month, Today is only there while another
/// day or month is shown.
fn header(monitor: &str, calendar: &Calendar) -> Block {
    let title = format!("{} {}", calendar.shown.month_name(), calendar.shown.year);
    let arrow = |key: &str, glyph: &str, step: i32| {
        let button = ui::pill_button(
            monitor,
            key,
            ui::label(glyph, theme::TEXT_SIZE),
            ui::text_width(glyph, theme::TEXT_SIZE),
            (cal::HEADER - ui::text_width(glyph, theme::TEXT_SIZE)) / 2.0,
            cal::HEADER,
            move |_| calendar::step_month(step),
        );
        // no box, only an edge that lights up under the mouse
        let button = button.fill(ui::CLEAR).radius(cal::HEADER_RADIUS);
        let hovered = hover::amount(monitor, key);
        ui::rim_between(button, cal::HEADER_RADIUS, &edge::NONE, &edge::LIT, hovered)
    };
    let mut buttons: Vec<Box<dyn Widget>> = Vec::new();
    if !calendar.at_today() {
        buttons.push(Box::new(ui::button(
            monitor,
            "cal-today",
            "Today",
            cal::HEADER,
            cal::HEADER_RADIUS,
            |_| calendar::show_today(),
        )));
        buttons.push(Box::new(Rectangle::new().width(cal::ROW_GAP).height(1.0)));
    }
    buttons.push(Box::new(arrow("cal-prev", cal::PREV, -1)));
    buttons.push(Box::new(arrow("cal-next", cal::NEXT, 1)));
    let row = Row::new(children![
        ui::bold(&title, theme::TEXT_SIZE),
        Row::new(buttons).align(Center)
    ])
    .width(cal::INNER - cal::TEXT_INSET)
    .justify(Justify::SpaceBetween)
    .align(Center);
    (Box::new(inset(row, cal::HEADER)), cal::HEADER)
}

/// Text lines up with the boxes of the days, not with the grid's edge.
fn inset(content: impl Widget + 'static, height: f32) -> Rectangle {
    Rectangle::new()
        .width(cal::INNER)
        .height(height)
        .padding(Padding {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: cal::TEXT_INSET,
        })
        .align_child(Start, Center)
        .child(content)
}

/// `Mo Tu We Th Fr Sa Su`, one per grid column.
fn weekdays() -> Block {
    let height = ui::line_height(cal::SMALL, false);
    let cells: Vec<Box<dyn Widget>> = date::weekday_initials()
        .map(|initials| {
            Box::new(
                Rectangle::new()
                    .width(cal::CELL)
                    .height(height)
                    .align_child(Center, Center)
                    .child(ui::dim(initials, cal::SMALL)),
            ) as Box<dyn Widget>
        })
        .collect();
    (Box::new(Row::new(cells)), height)
}

/// Six weeks from the Monday on or before the 1st; the wheel steps months.
fn grid(monitor: &str, calendar: &Calendar) -> Block {
    let start = calendar.shown.grid_start();
    let weeks: Vec<Box<dyn Widget>> = (0..WEEKS)
        .map(|week| {
            let days: Vec<Box<dyn Widget>> = (0..7)
                .map(|weekday| {
                    let index = week * 7 + weekday;
                    let day = start.add_days(index as i32);
                    Box::new(day_cell(monitor, calendar, day, index)) as Box<dyn Widget>
                })
                .collect();
            Box::new(Row::new(days)) as Box<dyn Widget>
        })
        .collect();
    let height = WEEKS as f32 * cal::CELL;
    let grid = Rectangle::new()
        .width(cal::INNER)
        .height(height)
        .on_scroll(|scroll| {
            let months = wheel::steps("calendar", scroll.y);
            if months != 0 {
                calendar::step_month(months);
            }
        })
        .child(Column::new(weeks));
    (Box::new(grid), height)
}

/// One day: its number with a dot under it if tasks are due. The selected day is a
/// piece of ice with dark text, today's number is ice, weekends are quieter and days of
/// the neighbouring months grey. Clicking selects it. Hover keys are per cell (`cal-day-0` to
/// `cal-day-41`), not per date, so browsing months doesn't pile up fades.
fn day_cell(monitor: &str, calendar: &Calendar, day: Date, index: usize) -> Rectangle {
    let key = format!("cal-day-{index}");
    let is_today = day == calendar.today;
    let selected = day == calendar.selected;
    let has_tasks = calendar.due_on(day).next().is_some();
    let hovered = hover::amount(monitor, &key);

    let color = if selected {
        theme::INK
    } else if is_today {
        theme::ACCENT
    } else if !calendar.shown.same_month(day) {
        cal::OUTSIDE
    } else if day.weekday() >= 5 {
        cal::WEEKEND
    } else {
        theme::FG
    };
    let number = day.day.to_string();
    let number = if selected || is_today {
        ui::bold(&number, theme::TEXT_SIZE)
    } else {
        ui::label(&number, theme::TEXT_SIZE)
    };
    let marker = |fill: &str| {
        Rectangle::new()
            .width(cal::DOT)
            .height(cal::DOT)
            .radius(cal::DOT / 2.0)
            .fill(fill)
    };
    // a clear twin above balances the dot, so the number sits in the middle
    let marked = children![
        marker(ui::CLEAR),
        number.color(Color::from(color)),
        marker(if has_tasks { color } else { ui::CLEAR })
    ];

    let (fill, rest, lit) = if selected {
        (Color::from(theme::ACCENT), &edge::ICE, &edge::ICE_LIT)
    } else {
        let fill = ui::mix(ui::CLEAR, cal::DAY_HOVER, hovered);
        (fill, &edge::NONE, &edge::DAY_LIT)
    };
    let inner = cal::CELL - 2.0 * cal::CELL_INSET;
    let day_box = Rectangle::new()
        .width(inner)
        .height(inner)
        .fill(fill)
        .radius(cal::DAY_RADIUS)
        .align_child(Center, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| calendar::select(day))
        .child(Column::new(marked).gap(cal::DOT_GAP).align(Center));
    let day_box = ui::rim_between(day_box, cal::DAY_RADIUS, rest, lit, hovered);
    Rectangle::new()
        .width(cal::CELL)
        .height(cal::CELL)
        .padding(cal::CELL_INSET)
        .child(day_box)
}

fn separator() -> Block {
    let line = Rectangle::new()
        .width(cal::INNER)
        .height(1.0)
        .fill(theme::LINE);
    (Box::new(line), 1.0)
}

/// `Sunday 20 December`, plus "Today" when it is; the year only when it isn't
/// this year's.
fn day_title(selected: Date, today: Date) -> Block {
    let mut title = format!(
        "{} {} {}",
        selected.weekday_name(),
        selected.day,
        selected.month_name()
    );
    if selected.year != today.year {
        title.push_str(&format!(" {}", selected.year));
    }
    let height = ui::line_height(theme::TEXT_SIZE, true);
    let mut parts: Vec<Box<dyn Widget>> = vec![Box::new(ui::bold(&title, theme::TEXT_SIZE))];
    if selected == today {
        parts.push(Box::new(ui::dim("Today", cal::SMALL)));
    }
    let row = Row::new(parts)
        .width(cal::TEXT_WIDTH)
        .justify(Justify::SpaceBetween)
        .align(Center);
    (Box::new(inset(row, height)), height)
}

/// What the task list shows, before it's turned into widgets (kept apart so
/// the selection logic is testable without Amane).
#[derive(Debug, PartialEq, Eq)]
enum Line<'a> {
    /// A task due on the selected day.
    Due(&'a Task),
    /// Only under today, after its own tasks: a task whose day has passed.
    Overdue(&'a Task),
    /// "+N more" when there are over MAX_TASKS.
    More(usize),
    /// "Nothing due", "Loading…", or what went wrong reading the tasks.
    Note(&'a str),
}

/// Today's own tasks come before the overdue ones, so a long overdue backlog
/// can't push them past the "+N more" cut.
fn lines(calendar: &Calendar) -> Vec<Line<'_>> {
    if !calendar.loaded {
        return vec![Line::Note("Loading…")];
    }
    if let Some(problem) = &calendar.problem {
        return vec![Line::Note(problem)];
    }
    let mut lines: Vec<Line<'_>> = calendar.due_on(calendar.selected).map(Line::Due).collect();
    if calendar.selected == calendar.today {
        lines.extend(calendar.overdue().map(Line::Overdue));
    }
    if lines.is_empty() {
        return vec![Line::Note("Nothing due")];
    }
    if lines.len() > cal::MAX_TASKS {
        // the last visible slot becomes the count, so the total stays MAX_TASKS
        let hidden = lines.len() - (cal::MAX_TASKS - 1);
        lines.truncate(cal::MAX_TASKS - 1);
        lines.push(Line::More(hidden));
    }
    lines
}

fn task_list(calendar: &Calendar) -> Block {
    let row_height = ui::line_height(theme::TEXT_SIZE, false);
    let rows: Vec<Box<dyn Widget>> = lines(calendar)
        .into_iter()
        .map(|line| Box::new(task_line(&line, row_height)) as Box<dyn Widget>)
        .collect();
    let height =
        rows.len() as f32 * row_height + cal::ROW_GAP * rows.len().saturating_sub(1) as f32;
    (Box::new(Column::new(rows).gap(cal::ROW_GAP)), height)
}

/// `15:30  Dentist  health`: time (or, overdue, the day in ice), the
/// description cut to fit, and the project, dim.
fn task_line(line: &Line<'_>, height: f32) -> Row {
    let (task, when) = match *line {
        Line::Due(task) => (
            task,
            ui::dim(task.time.as_deref().unwrap_or(""), cal::SMALL),
        ),
        Line::Overdue(task) => (
            task,
            ui::label(&short_date(task.due), cal::SMALL).color(Color::from(theme::ACCENT)),
        ),
        Line::More(count) => return note(&format!("+{count} more"), height),
        Line::Note(text) => return note(text, height),
    };
    // wide enough for "10 Dec" and "15:30"
    let when_width = ui::text_width("10 Dec", cal::SMALL);
    let project_width = ui::text_width(&task.project, cal::SMALL).min(cal::INNER / 4.0);
    let gaps = if task.project.is_empty() { 1.0 } else { 2.0 };
    let description_width = cal::INNER - when_width - project_width - gaps * cal::COLUMN_GAP;

    let cell = |width: f32, text: Text| {
        Box::new(
            Rectangle::new()
                .width(width)
                .height(height)
                .align_child(Start, Center)
                .child(text),
        ) as Box<dyn Widget>
    };
    let mut cells = vec![
        cell(when_width, when),
        cell(
            description_width,
            ui::label(&task.description, theme::TEXT_SIZE).elide(),
        ),
    ];
    if !task.project.is_empty() {
        cells.push(cell(
            project_width,
            ui::dim(&task.project, cal::SMALL).elide(),
        ));
    }
    Row::new(cells).gap(cal::COLUMN_GAP).align(Center)
}

fn note(text: &str, height: f32) -> Row {
    let text = Rectangle::new()
        .width(Parent)
        .height(height)
        .align_child(Start, Center)
        .child(ui::dim(text, cal::SMALL));
    Row::new(children![text])
}

/// `10 Dec`
fn short_date(day: Date) -> String {
    format!("{} {}", day.day, &day.month_name()[..3])
}

#[cfg(test)]
mod tests {
    use super::{Line, lines, short_date};
    use crate::date::Date;
    use crate::parse::{self, Task};
    use crate::services::calendar::Calendar;
    use crate::theme::cal;

    fn date(text: &str) -> Date {
        Date::parse(text).expect(text)
    }

    fn calendar(selected: &str, tasks: Vec<Task>) -> Calendar {
        let today = date("2026-12-20");
        Calendar::for_test(today, date(selected), tasks)
    }

    fn sample() -> Vec<Task> {
        parse::tasks(
            "2026-12-10\t00:00\t\tOld thing\n\
             2026-12-20\t09:00\twork\tStandup\n\
             2026-12-20\t00:00\t\tLaundry\n\
             2026-12-22\t15:30\thealth\tDentist\n",
        )
        .unwrap()
    }

    fn descriptions<'a>(lines: &[Line<'a>]) -> Vec<String> {
        lines
            .iter()
            .map(|line| match line {
                Line::Due(task) => task.description.clone(),
                Line::Overdue(task) => format!("!{}", task.description),
                Line::More(count) => format!("+{count}"),
                Line::Note(text) => (*text).to_owned(),
            })
            .collect()
    }

    #[test]
    fn today_lists_its_own_tasks_then_overdue() {
        let today = calendar("2026-12-20", sample());
        assert_eq!(
            descriptions(&lines(&today)),
            ["Laundry", "Standup", "!Old thing"]
        );
    }

    #[test]
    fn overdue_backlog_never_hides_todays_tasks() {
        let mut out: String = (1..=9)
            .map(|day| format!("2026-12-{day:02}\t00:00\t\tOld {day}\n"))
            .collect();
        out.push_str("2026-12-20\t09:00\t\tStandup\n2026-12-20\t00:00\t\tLaundry\n");
        let today = calendar("2026-12-20", parse::tasks(&out).unwrap());
        let shown = descriptions(&lines(&today));
        assert_eq!(shown.len(), cal::MAX_TASKS);
        assert_eq!(&shown[..3], ["Laundry", "Standup", "!Old 1"]);
        assert_eq!(shown.last().map(String::as_str), Some("+4"));
    }

    #[test]
    fn problems_replace_the_list() {
        let mut broken = calendar("2026-12-20", Vec::new());
        broken.problem = Some("Taskwarrior not found".into());
        assert_eq!(descriptions(&lines(&broken)), ["Taskwarrior not found"]);
    }

    #[test]
    fn other_days_list_only_their_tasks() {
        let other = calendar("2026-12-22", sample());
        assert_eq!(descriptions(&lines(&other)), ["Dentist"]);
        let empty = calendar("2026-12-23", sample());
        assert_eq!(descriptions(&lines(&empty)), ["Nothing due"]);
    }

    #[test]
    fn long_days_end_in_a_count() {
        let many: String = (0..12)
            .map(|i| format!("2026-12-22\t10:{i:02}\t\tTask {i}\n"))
            .collect();
        let day = calendar("2026-12-22", parse::tasks(&many).unwrap());
        let shown = lines(&day);
        assert_eq!(shown.len(), cal::MAX_TASKS);
        assert_eq!(shown.last(), Some(&Line::More(12 - (cal::MAX_TASKS - 1))));
    }

    #[test]
    fn loading_note() {
        let mut loading = calendar("2026-12-20", sample());
        loading.loaded = false;
        assert_eq!(descriptions(&lines(&loading)), ["Loading…"]);
    }

    #[test]
    fn short_dates() {
        assert_eq!(short_date(date("2026-12-10")), "10 Dec");
        assert_eq!(short_date(date("2027-05-01")), "1 May");
    }
}
