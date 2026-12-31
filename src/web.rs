use crate::{Shift, dom::*, hours, month_view};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static SHIFTS: RefCell<Vec<Shift>> = RefCell::new(load("shifts", Vec::new()));
}

fn row(s: &Shift) -> String {
    let date = s.date.split('-').rev().collect::<Vec<_>>().join("/");
    format!(
        r#"<tr><td>{}</td><td>{} – {}</td><td>{}</td><td>{}</td><td><b>{}</b></td><td>{}</td>
        <td><button class="btn sm danger" aria-label="Xóa ca" data-del="{}">✕</button></td></tr>"#,
        escape(&date),
        escape(&s.start),
        escape(&s.end),
        fmt(s.duration(), 2),
        vnd(s.rate),
        vnd(s.pay()),
        escape(&s.note),
        s.id
    )
}

fn render() {
    let month = value("month");
    SHIFTS.with_borrow(|shifts| {
        let view = month_view(shifts,&month);
        let total:f64 = view.iter().map(|s|s.duration()).sum();
        let pay:f64 = view.iter().map(|s|s.pay()).sum();
        text("s-shifts",view.len().to_string());
        text("s-hours",format!("{}h",fmt(total,1)));
        text("s-pay",vnd(pay));
        if view.is_empty() {
            let suffix = if month.is_empty() {""} else {" trong tháng này"};
            html("list",format!(r#"<div class="empty">Chưa có ca làm nào{suffix}. Thêm ca đầu tiên ở trên nhé!</div>"#));
            return;
        }
        let rows:String = view.into_iter().map(row).collect();
        html("list",format!(r#"<div style="overflow-x:auto"><table><thead><tr><th>Ngày</th><th>Giờ</th><th>Số giờ</th><th>Lương/giờ</th><th>Tiền ca</th><th>Ghi chú</th><th></th></tr></thead><tbody>{rows}</tbody></table></div>"#));
    });
}

#[wasm_bindgen(start)]
pub fn start() {
    set_value("date", &today());
    on("btn-add", "click", |_| {
        let [date, start, end] = ["date", "start", "end"].map(value);
        if date.is_empty() || hours(&start, &end).is_none() {
            toast("Nhập đủ ngày, giờ vào và giờ ra");
            return;
        }
        SHIFTS.with_borrow_mut(|shifts| {
            let id = new_id(shifts.iter().map(|s| s.id));
            shifts.push(Shift {
                id,
                date,
                start,
                end,
                rate: num("rate"),
                note: value("note").trim().to_owned(),
            });
            save("shifts", shifts);
        });
        set_value("note", "");
        render();
        toast("Đã thêm ca làm");
    });
    on("month", "change", |_| render());
    on("list", "click", |event| {
        let Some(id) = data(&event, "del").and_then(|s| s.parse::<u64>().ok()) else {
            return;
        };
        SHIFTS.with_borrow_mut(|shifts| {
            shifts.retain(|s| s.id != id);
            save("shifts", shifts);
        });
        render();
        toast("Đã xóa ca");
    });
    render();
}
