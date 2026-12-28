const $ = (s, r = document) => r.querySelector(s);
const $$ = (s, r = document) => Array.from(r.querySelectorAll(s));
const store = {
  get(k, d) { try { const v = JSON.parse(localStorage.getItem('tool:' + k)); return v === null || v === undefined ? d : v; } catch (e) { return d; } },
  set(k, v) { try { localStorage.setItem('tool:' + k, JSON.stringify(v)); } catch (e) {} }
};
const fmt = (n, d = 0) => Number(n || 0).toLocaleString('vi-VN', { maximumFractionDigits: d });
const vnd = (n) => fmt(Math.round(Number(n) || 0)) + '₫';
const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
let __toastTimer;
function toast(msg) {
  const t = $('#toast'); if (!t) return;
  t.textContent = msg; t.classList.add('show');
  clearTimeout(__toastTimer); __toastTimer = setTimeout(() => t.classList.remove('show'), 2200);
}
function download(name, content, type = 'text/plain') {
  const b = content instanceof Blob ? content : new Blob([content], { type: type + ';charset=utf-8' });
  const a = document.createElement('a'); a.href = URL.createObjectURL(b); a.download = name; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1500);
}
async function copy(text) {
  try { await navigator.clipboard.writeText(text); toast('Đã copy!'); }
  catch (e) { toast('Không copy tự động được — hãy bôi đen và copy thủ công'); }
}

// ---------- logic của tool ----------
$('#date').value = new Date().toISOString().slice(0, 10);
let shifts = store.get('shifts', []);
function hoursOf(s) {
  const a = s.start.split(':').map(Number);
  const b = s.end.split(':').map(Number);
  let h = (b[0] * 60 + b[1] - a[0] * 60 - a[1]) / 60;
  if (h <= 0) h += 24;
  return h;
}
function render() {
  const month = $('#month').value;
  const view = shifts.filter((s) => !month || s.date.slice(0, 7) === month).sort((x, y) => (x.date < y.date ? 1 : -1));
  const totalH = view.reduce((sum, s) => sum + hoursOf(s), 0);
  const totalPay = view.reduce((sum, s) => sum + hoursOf(s) * (Number(s.rate) || 0), 0);
  $('#s-shifts').textContent = view.length;
  $('#s-hours').textContent = fmt(totalH, 1) + 'h';
  $('#s-pay').textContent = vnd(totalPay);
  if (!view.length) { $('#list').innerHTML = '<div class="empty">Chưa có ca làm nào' + (month ? ' trong tháng này' : '') + '. Thêm ca đầu tiên ở trên nhé!</div>'; return; }
  $('#list').innerHTML = '<div style="overflow-x:auto"><table><thead><tr><th>Ngày</th><th>Giờ</th><th>Số giờ</th><th>Lương/giờ</th><th>Tiền ca</th><th>Ghi chú</th><th></th></tr></thead><tbody>' +
    view.map((s) => {
      const h = hoursOf(s);
      return '<tr><td>' + esc(s.date.split('-').reverse().join('/')) + '</td><td>' + esc(s.start) + ' – ' + esc(s.end) + '</td><td>' + fmt(h, 2) + '</td><td>' + vnd(s.rate) + '</td><td><b>' + vnd(h * s.rate) + '</b></td><td>' + esc(s.note || '') + '</td><td><button class="btn sm danger" data-del="' + s.id + '">✕</button></td></tr>';
    }).join('') + '</tbody></table></div>';
}
$('#btn-add').addEventListener('click', () => {
  const date = $('#date').value, start = $('#start').value, end = $('#end').value;
  if (!date || !start || !end) { toast('Nhập đủ ngày, giờ vào và giờ ra'); return; }
  shifts.push({ id: Date.now(), date: date, start: start, end: end, rate: Number($('#rate').value) || 0, note: $('#note').value.trim() });
  store.set('shifts', shifts);
  $('#note').value = '';
  render(); toast('Đã thêm ca làm');
});
$('#month').addEventListener('change', render);
$('#list').addEventListener('click', (e) => {
  const b = e.target.closest('[data-del]');
  if (!b) return;
  shifts = shifts.filter((s) => String(s.id) !== b.dataset.del);
  store.set('shifts', shifts); render(); toast('Đã xóa ca');
});
render();
