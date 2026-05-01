const { invoke } = window.__TAURI__.core;
const canvas = document.getElementById('canvas');
const ctx = canvas.getContext('2d');

canvas.width = window.innerWidth;
canvas.height = window.innerHeight;

const boxes = [];
let drawing = false;
let startX = 0, startY = 0, curX = 0, curY = 0;

function redraw() {
  ctx.clearRect(0, 0, canvas.width, canvas.height);
  for (const b of boxes) {
    ctx.strokeStyle = '#4A9EFF';
    ctx.lineWidth = 2;
    ctx.strokeRect(b.x, b.y, b.w, b.h);
    ctx.fillStyle = 'rgba(74, 158, 255, 0.08)';
    ctx.fillRect(b.x, b.y, b.w, b.h);
  }
  if (drawing) {
    const w = curX - startX, h = curY - startY;
    ctx.strokeStyle = '#4A9EFF';
    ctx.lineWidth = 2;
    ctx.strokeRect(startX, startY, w, h);
    ctx.fillStyle = 'rgba(74, 158, 255, 0.08)';
    ctx.fillRect(startX, startY, w, h);
  }
}

canvas.addEventListener('mousedown', e => {
  drawing = true;
  startX = e.clientX; startY = e.clientY;
  curX = e.clientX; curY = e.clientY;
});

canvas.addEventListener('mousemove', e => {
  if (!drawing) return;
  curX = e.clientX; curY = e.clientY;
  redraw();
});

canvas.addEventListener('mouseup', e => {
  if (!drawing) return;
  drawing = false;
  const w = e.clientX - startX, h = e.clientY - startY;
  if (Math.abs(w) > 4 && Math.abs(h) > 4) {
    boxes.push({
      x: Math.min(startX, e.clientX),
      y: Math.min(startY, e.clientY),
      w: Math.abs(w),
      h: Math.abs(h)
    });
  }
  redraw();
});

document.addEventListener('keydown', async e => {
  if (e.key === 'Enter' && boxes.length > 0) {
    await invoke('submit_boxes', { boxes });
  }
  if (e.key === 'Escape') {
    await invoke('close_overlay');
  }
});
