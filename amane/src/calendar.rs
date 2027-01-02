//! Calendar popup under the clock: a month grid where days with Taskwarrior
//! tasks due get a dot (yellow if the day has passed), and the selected day's tasks
//! below it. Under today the late ones come first. Read-only.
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
    Padding, Rectangle, Row, Service, Start, Text, Vertical, Widget, children,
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
        task_list(monitor, &calendar),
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
    let dot = if !has_tasks {
        ui::CLEAR
    } else if day < calendar.today && !selected {
        cal::LATE
    } else {
        color
    };
    // a clear twin above balances the dot, so the number sits in the middle
    let marked = children![
        marker(ui::CLEAR),
        number.color(Color::from(color)),
        marker(dot)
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
    /// Only under today, before its own tasks: a task whose day has passed, and how many
    /// days ago that was.
    Late(&'a Task, i64),
    /// "+N late": the late tasks there is no room for.
    MoreLate(usize),
    /// "+N more", the same for the day's own.
    More(usize),
    /// Nothing due on the selected day, but this is the next task after it.
    Next(&'a Task),
    /// "Nothing due", "Loading…", or what went wrong reading the tasks.
    Note(&'a str),
}

/// The late ones come first. If there isn't room for all, they are the ones left out, so
/// a long backlog can't push today's own tasks off the list.
fn lines(calendar: &Calendar) -> Vec<Line<'_>> {
    if !calendar.loaded {
        return vec![Line::Note("Loading…")];
    }
    if let Some(problem) = &calendar.problem {
        return vec![Line::Note(problem)];
    }
    let mut own: Vec<Line<'_>> = calendar.due_on(calendar.selected).map(Line::Due).collect();
    let mut late = Vec::new();
    if calendar.selected == calendar.today {
        late.extend(
            calendar
                .overdue()
                .map(|task| Line::Late(task, task.due.days_until(calendar.today))),
        );
    }
    if own.is_empty() && late.is_empty() {
        let next = calendar.next_after(calendar.selected);
        return vec![next.map_or(Line::Note("Nothing due"), Line::Next)];
    }
    // the last line that fits becomes the count, so the total stays in bounds
    cut(
        &mut late,
        cal::MAX_TASKS.saturating_sub(own.len()).max(1),
        Line::MoreLate,
    );
    cut(&mut own, cal::MAX_TASKS - late.len(), Line::More);
    late.append(&mut own);
    late
}

/// Leaves at most `room` lines: the last one says how many are missing.
fn cut<'a>(lines: &mut Vec<Line<'a>>, room: usize, count: fn(usize) -> Line<'a>) {
    if lines.len() > room {
        let hidden = lines.len() - (room - 1);
        lines.truncate(room - 1);
        lines.push(count(hidden));
    }
}

fn task_list(monitor: &str, calendar: &Calendar) -> Block {
    let row_height = ui::line_height(theme::TEXT_SIZE, false);
    let rows: Vec<Box<dyn Widget>> = lines(calendar)
        .into_iter()
        .map(|line| {
            let row = task_line(monitor, &line, row_height);
            Box::new(inset(row, row_height)) as Box<dyn Widget>
        })
        .collect();
    let height =
        rows.len() as f32 * row_height + cal::ROW_GAP * rows.len().saturating_sub(1) as f32;
    (Box::new(Column::new(rows).gap(cal::ROW_GAP)), height)
}

/// `Dentist  health      15:30`: the task, its project, and at the end the time or how
/// late it is. The project goes if there's no room for it; the task is never cut for it.
fn task_line(monitor: &str, line: &Line<'_>, height: f32) -> Row {
    let (task, when) = match *line {
        Line::Due(task) => (
            task,
            ui::label(task.time.as_deref().unwrap_or(""), cal::SMALL)
                .color(Color::from(theme::PALE_TEXT)),
        ),
        Line::Late(task, days) => (
            task,
            ui::label(&days_late(days), cal::SMALL).color(Color::from(cal::LATE)),
        ),
        Line::MoreLate(count) => {
            return note(
                ui::label(&format!("+{count} late"), cal::SMALL).color(Color::from(cal::LATE)),
            );
        }
        Line::More(count) => return note(ui::dim(&format!("+{count} more"), cal::SMALL)),
        Line::Note(text) => return note(ui::dim(text, cal::SMALL)),
        Line::Next(task) => return next_task(monitor, task.due, height),
    };
    let when_width = match *line {
        Line::Late(_, days) => ui::text_width(&days_late(days), cal::SMALL),
        _ => ui::text_width(task.time.as_deref().unwrap_or(""), cal::SMALL),
    };
    let room = cal::TEXT_WIDTH - when_width.ceil() - cal::COLUMN_GAP;
    let task_width = ui::text_width(&task.description, theme::TEXT_SIZE)
        .ceil()
        .min(room);
    let project_width = ui::text_width(&task.project, cal::SMALL).ceil();

    let mut what = children![cell(
        task_width,
        height,
        ui::label(&task.description, theme::TEXT_SIZE).elide()
    )];
    if !task.project.is_empty() && task_width + cal::COLUMN_GAP + project_width <= room {
        let project = ui::dim(&task.project, cal::SMALL);
        what.push(Box::new(cell(project_width, height, project)));
    }
    Row::new(children![Row::new(what).gap(cal::COLUMN_GAP), when])
        .width(cal::TEXT_WIDTH)
        .justify(Justify::SpaceBetween)
        .align(Center)
}

fn cell(width: f32, height: f32, text: Text) -> Rectangle {
    Rectangle::new()
        .width(width)
        .height(height)
        .align_child(Start, Center)
        .child(text)
}

/// `Nothing due. Next: Mon 4 Jan`, which goes to that day on a click.
fn next_task(monitor: &str, day: Date, height: f32) -> Row {
    let key = "cal-next-task";
    let text = format!("Nothing due. Next: {}", short_date(day));
    let (note, date) = text.split_at(text.len() - short_date(day).len());
    let color = ui::mix(theme::ACCENT, theme::FG, hover::amount(monitor, key));
    let button = Rectangle::new()
        .width(ui::text_width(&text, cal::SMALL).ceil())
        .height(height)
        .align_child(Start, Center)
        .on_hover(hover::track(monitor, key))
        .on_click(move |_| calendar::select(day))
        .child(Row::new(children![
            ui::dim(note, cal::SMALL),
            ui::label(date, cal::SMALL).color(color)
        ]));
    Row::new(children![button])
}

fn note(text: Text) -> Row {
    Row::new(children![text])
}

fn days_late(days: i64) -> String {
    let unit = if days == 1 { "day" } else { "days" };
    format!("{days} {unit} late")
}

/// `Thu 10 Dec`
fn short_date(day: Date) -> String {
    let (weekday, month) = (&day.weekday_name()[..3], &day.month_name()[..3]);
    format!("{weekday} {} {month}", day.day)
}

#[cfg(test)]
mod tests {
    use super::{Line, days_late, lines, short_date};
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
                Line::Late(task, days) => format!("{} !{days}", task.description),
                Line::MoreLate(count) => format!("+{count} late"),
                Line::More(count) => format!("+{count}"),
                Line::Next(task) => format!("next {}", task.description),
                Line::Note(text) => (*text).to_owned(),
            })
            .collect()
    }

    #[test]
    fn today_lists_late_tasks_then_its_own() {
        let today = calendar("2026-12-20", sample());
        assert_eq!(
            descriptions(&lines(&today)),
            ["Old thing !10", "Laundry", "Standup"]
        );
    }

    #[test]
    fn a_backlog_never_hides_todays_tasks() {
        let mut out: String = (1..=9)
            .map(|day| format!("2026-12-{day:02}\t00:00\t\tOld {day}\n"))
            .collect();
        out.push_str("2026-12-20\t09:00\t\tStandup\n2026-12-20\t00:00\t\tLaundry\n");
        let today = calendar("2026-12-20", parse::tasks(&out).unwrap());
        let shown = descriptions(&lines(&today));
        assert_eq!(shown.len(), cal::MAX_TASKS);
        assert_eq!(shown[0], "Old 1 !19");
        assert_eq!(&shown[5..], ["+4 late", "Laundry", "Standup"]);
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
        let between = calendar("2026-12-21", sample());
        assert_eq!(descriptions(&lines(&between)), ["next Dentist"]);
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
    fn a_full_day_still_counts_what_is_late() {
        let mut out = String::from("2026-12-01\t00:00\t\tOld\n2026-12-02\t00:00\t\tOlder\n");
        for i in 0..12 {
            out.push_str(&format!("2026-12-20\t10:{i:02}\t\tTask {i}\n"));
        }
        let today = calendar("2026-12-20", parse::tasks(&out).unwrap());
        let shown = lines(&today);
        assert_eq!(shown.len(), cal::MAX_TASKS);
        assert_eq!(shown[0], Line::MoreLate(2));
        assert_eq!(shown.last(), Some(&Line::More(12 - (cal::MAX_TASKS - 2))));
    }

    #[test]
    fn loading_note() {
        let mut loading = calendar("2026-12-20", sample());
        loading.loaded = false;
        assert_eq!(descriptions(&lines(&loading)), ["Loading…"]);
    }

    #[test]
    fn short_dates() {
        assert_eq!(short_date(date("2026-12-10")), "Thu 10 Dec");
        assert_eq!(short_date(date("2027-05-01")), "Sat 1 May");
    }

    #[test]
    fn one_day_is_not_days() {
        assert_eq!(days_late(1), "1 day late");
        assert_eq!(days_late(12), "12 days late");
    }
}
