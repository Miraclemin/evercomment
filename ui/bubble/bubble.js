const { invoke, convertFileSrc } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const responseEl = document.getElementById('response');
const questionEl = document.getElementById('question');
const sendBtn = document.getElementById('send');

let streaming = false;

async function sendQuestion() {
  const q = questionEl.value.trim();
  if (!q || streaming) return;

  streaming = true;
  sendBtn.disabled = true;
  responseEl.classList.remove('empty');
  responseEl.textContent = '';
  questionEl.value = '';

  await invoke('ask_ai', { question: q });
}

listen('ai-token', (event) => {
  responseEl.textContent += event.payload;
});

listen('ai-done', () => {
  streaming = false;
  sendBtn.disabled = false;
  questionEl.focus();
});

listen('ai-error', (event) => {
  responseEl.textContent = '错误: ' + event.payload;
  streaming = false;
  sendBtn.disabled = false;
});

sendBtn.addEventListener('click', sendQuestion);

questionEl.addEventListener('keydown', e => {
  if (e.key === 'Enter') sendQuestion();
  if (e.key === 'Escape') invoke('close_bubble');
});
