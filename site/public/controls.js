const root = document.documentElement;
const os = matchMedia('(prefers-color-scheme: dark)');
const theme = document.querySelector('#theme');
const system = document.querySelector('#system');
const feedback = document.querySelector('#feedback');
let timer;
function announce(text) {
  feedback.textContent = text;
  clearTimeout(timer);
  timer = setTimeout(() => { feedback.textContent = ''; }, 4000);
}
function nextTheme() {
  const current = root.dataset.theme || (os.matches ? 'dark' : 'light');
  return current === 'dark' ? 'light' : 'dark';
}
function refresh() {
  theme.title = 'Switch to ' + nextTheme() + ' theme';
  theme.setAttribute('aria-label', theme.title);
}
function choose(value) {
  if (value) root.dataset.theme = value;
  else delete root.dataset.theme;
  try {
    if (value) localStorage.setItem('bap.theme', value);
    else localStorage.removeItem('bap.theme');
  } catch {}
  refresh();
}
theme.hidden = system.hidden = false;
theme.onclick = () => choose(nextTheme());
system.onclick = () => { choose(null); announce('Following system theme'); };
os.addEventListener('change', refresh);
refresh();

for (const pre of document.querySelectorAll('pre')) {
  const source = pre.querySelector('[id]');
  const button = document.createElement('button');
  button.className = 'copy';
  button.type = 'button';
  button.textContent = 'Copy';
  button.setAttribute('aria-label', 'Copy ' + source.id);
  pre.before(button);
  button.onclick = async () => {
    try {
      await navigator.clipboard.writeText(source.textContent);
      announce('Copied to clipboard');
    } catch {
      const range = document.createRange();
      range.selectNodeContents(source);
      const selection = getSelection();
      selection.removeAllRanges();
      selection.addRange(range);
      announce('Text selected. Use your device’s Copy command.');
    }
  };
}

const skip = document.querySelector('.skip');
skip.hidden = false;
skip.onclick = () => document.querySelector('main').focus();
