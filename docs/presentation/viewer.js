(() => {
  const byId = id => document.getElementById(id);
  const deck = byId("deck");
  const englishSlides = byId("english-slides");
  const address = new URL(location.href);
  const english = !!englishSlides && address.searchParams.get("lang") === "en";
  const languageButton = byId("language");
  if (englishSlides) {
    languageButton.hidden = false;
    languageButton.lang = english ? "ru" : "en";
    languageButton.textContent = english ? "Русский" : "English";
    languageButton.addEventListener("click", () => {
      address.searchParams.set("lang", english ? "ru" : "en");
      address.hash = location.hash;
      location.replace(address);
    });
  }
  if (english) {
    document.documentElement.lang = "en";
    document.title = "From pair to brood · Guppy Garden";
    const text = {
      ".brand strong": "Guppy Garden", ".brand span": "Game walkthrough",
      "#contents": "Contents", "#fullscreen": "Fullscreen",
      "#outline-title": "Contents",
      "#zoom-title": "Game screenshot",
    };
    for (const [selector, label] of Object.entries(text)) document.querySelector(selector).textContent = label;
    const accessibility = {
      ".tools": "Presentation controls", ".controls": "Slide navigation",
      "#counter": "Slide number", "#previous": "Previous slide", "#next": "Next slide",
      "#chapters": "Slide contents",
    };
    for (const [selector, label] of Object.entries(accessibility)) document.querySelector(selector).setAttribute("aria-label", label);
    byId("previous").title = accessibility["#previous"];
    byId("next").title = accessibility["#next"];
    document.querySelectorAll("[data-close]").forEach(button => { button.textContent = "Close"; });
    const localized = englishSlides.content.cloneNode(true);
    for (const name of ["src", "poster"]) {
      const resources = new Map(Array.from(deck.querySelectorAll("[data-original-" + name + "]"),
        media => [media.getAttribute("data-original-" + name), media.getAttribute(name)]));
      for (const media of localized.querySelectorAll("[data-" + name + "]")) {
        const source = media.getAttribute("data-" + name);
        media.setAttribute(name, resources.get(source) || source);
      }
    }
    deck.replaceChildren(localized);
  }
  const slides = Array.from(deck.querySelectorAll(".slide"));
  const previous = byId("previous");
  const next = byId("next");
  const outline = byId("outline");
  const chapters = byId("chapters");
  const zoom = byId("zoom");
  const fullscreen = byId("fullscreen");
  const titleOf = slide => slide.querySelector("h1, h2").innerText.replace(/\s+/g, " ").trim();
  const numberOf = index => String(index + 1).padStart(2, "0");
  const titles = slides.map(titleOf);
  let current = -1;

  function show(index) {
    if (index === current) return;
    if (current >= 0) {
      const video = slides[current].querySelector("video");
      if (video) video.pause();
    }
    current = index;
    slides.forEach((slide, i) => {
      slide.hidden = i !== index;
      if (i === index) chapters.children[i].setAttribute("aria-current", "step");
      else chapters.children[i].removeAttribute("aria-current");
    });
    previous.disabled = index === 0;
    next.disabled = index === slides.length - 1;
    byId("counter").textContent = numberOf(index) + " / " + slides.length;
    byId("progress").style.width = (index + 1) / slides.length * 100 + "%";
    const count = (english ? "Slide " : "Слайд ") + (index + 1) + (english ? " of " : " из ") + slides.length;
    byId("announcement").textContent = count + ". " + titles[index];
    deck.scrollTop = 0;
  }

  function fromAddress() {
    const index = slides.findIndex(slide => slide.id === location.hash.slice(1));
    show(Math.max(0, index));
  }

  function go(index) {
    if (index < 0 || index >= slides.length || index === current) return;
    show(index);
    location.hash = slides[index].id;
  }

  slides.forEach((slide, index) => {
    const link = document.createElement("a");
    const number = document.createElement("span");
    number.textContent = numberOf(index);
    number.setAttribute("aria-hidden", "true");
    link.href = "#" + slide.id;
    link.append(number, document.createTextNode(titles[index]));
    link.addEventListener("click", event => {
      event.preventDefault();
      outline.close();
      go(index);
    });
    chapters.append(link);
  });

  for (const image of deck.querySelectorAll("img[data-zoom]")) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "enlarge";
    button.setAttribute("aria-label", (english ? "Enlarge image. " : "Увеличить изображение. ") + image.alt);
    button.setAttribute("aria-haspopup", "dialog");
    image.replaceWith(button);
    button.append(image);
    button.addEventListener("click", () => {
      const large = new Image();
      large.src = image.src;
      large.alt = image.alt;
      byId("zoom-host").replaceChildren(large);
      zoom.showModal();
    });
  }

  for (const dialog of [outline, zoom]) {
    dialog.querySelector("[data-close]").addEventListener("click", () => dialog.close());
    dialog.addEventListener("click", event => {
      if (event.target !== dialog) return;
      const bounds = dialog.getBoundingClientRect();
      if (event.clientX < bounds.left || event.clientX > bounds.right ||
          event.clientY < bounds.top || event.clientY > bounds.bottom) dialog.close();
    });
  }
  byId("contents").addEventListener("click", () => {
    outline.showModal();
    chapters.children[current].focus();
  });
  previous.addEventListener("click", () => go(current - 1));
  next.addEventListener("click", () => go(current + 1));
  if (!document.fullscreenEnabled) fullscreen.hidden = true;
  fullscreen.addEventListener("click", async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await document.documentElement.requestFullscreen();
    } catch {
      byId("announcement").textContent = english ? "The browser did not allow fullscreen." : "Браузер не разрешил полноэкранный режим.";
    }
  });
  document.addEventListener("fullscreenchange", () => {
    fullscreen.textContent = document.fullscreenElement
      ? (english ? "Exit fullscreen" : "Свернуть экран")
      : (english ? "Fullscreen" : "Во весь экран");
  });
  document.addEventListener("keydown", event => {
    if (outline.open || zoom.open || event.altKey || event.ctrlKey || event.metaKey ||
        event.target.closest("video, input, textarea, select, [contenteditable=true]")) return;
    let index;
    switch (event.key) {
      case "ArrowRight": case "PageDown": index = current + 1; break;
      case "ArrowLeft": case "PageUp": index = current - 1; break;
      case "Home": index = 0; break;
      case "End": index = slides.length - 1; break;
      default: return;
    }
    event.preventDefault();
    go(index);
  });
  let start;
  deck.addEventListener("touchstart", event => {
    start = event.touches.length === 1 && !event.target.closest("video") ? event.touches[0] : null;
  }, {passive: true});
  deck.addEventListener("touchcancel", () => { start = null; });
  deck.addEventListener("touchend", event => {
    if (!start || !event.changedTouches.length) return;
    const dx = event.changedTouches[0].clientX - start.clientX;
    const dy = event.changedTouches[0].clientY - start.clientY;
    start = null;
    if (Math.abs(dx) > 70 && Math.abs(dx) > 2 * Math.abs(dy)) go(current + (dx < 0 ? 1 : -1));
  }, {passive: true});
  document.documentElement.classList.add("ready");
  window.addEventListener("hashchange", fromAddress);
  fromAddress();
})();
