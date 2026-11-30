// These pages also open directly from the extracted archive.
const pages = Array.from(document.querySelectorAll('main > img'));
if (pages.length > 1) {
  let language = navigator.language;
  try {
    if (window.parent !== window) language = window.parent.document.documentElement.lang;
  } catch { /* Use the browser language when embedded by another origin. */ }
  const english = !language.toLowerCase().startsWith('ru');
  const navigation = document.createElement('nav');
  navigation.setAttribute('aria-label', english ? 'Document pages' : 'Страницы документа');
  const previous = document.createElement('button');
  const next = document.createElement('button');
  const counter = document.createElement('span');
  previous.textContent = '←';
  next.textContent = '→';
  previous.title = english ? 'Previous page' : 'Предыдущая страница';
  next.title = english ? 'Next page' : 'Следующая страница';
  previous.setAttribute('aria-label', previous.title);
  next.setAttribute('aria-label', next.title);
  counter.setAttribute('aria-live', 'polite');
  navigation.append(previous, ' ', next, ' ', counter);
  document.querySelector('header').after(navigation);
  let current = 0;
  function show(index) {
    current = index;
    pages.forEach((page, i) => { page.hidden = i !== current; });
    previous.disabled = current === 0;
    next.disabled = current === pages.length - 1;
    counter.textContent = (current + 1) + ' / ' + pages.length;
  }
  previous.onclick = () => show(current - 1);
  next.onclick = () => show(current + 1);
  show(0);
}
