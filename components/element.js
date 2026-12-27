// <ui-icon> for Tauri. Placeholders are filled in by the build script from uiicons.json.
// Icons are loaded from the `uiicons` custom protocol, which serves the embedded pack.

class UiIconElement extends HTMLElement {
  static observedAttributes = ["name", "size", "color"];

  static cache = new Map();

  #requestId = 0;
  #abortController = null;

  connectedCallback() {
    this.style.display = "inline-flex";
    this.style.alignItems = "center";
    this.style.justifyContent = "center";
    this.style.color = "inherit";
    this.setAttribute("aria-hidden", "true");
    this.render();
  }

  disconnectedCallback() {
    this.#abortController?.abort();
    this.#requestId++;
  }

  attributeChangedCallback(name, oldValue, newValue) {
    if (oldValue === newValue || !this.isConnected) return;
    this.render();
  }

  get iconName() {
    return this.getAttribute("name") || "__DEFAULT_NAME__";
  }

  get iconSize() {
    return this.getAttribute("size") || "__DEFAULT_SIZE__";
  }

  get iconColor() {
    return (this.getAttribute("color") || "__DEFAULT_COLOR__").toLowerCase();
  }

  async render() {
    const requestId = ++this.#requestId;
    this.#abortController?.abort();
    this.#abortController = new AbortController();
    const { signal } = this.#abortController;

    const name = this.iconName;
    const size = this.iconSize;
    const color = this.iconColor;

    this.style.width = size;
    this.style.height = size;

    try {
      const svg = await this.#loadIcon(name, signal);
      if (requestId !== this.#requestId || !this.isConnected) return;

      const icon = svg.cloneNode(true);
      icon.setAttribute("width", "100%");
      icon.setAttribute("height", "100%");
      icon.setAttribute("aria-hidden", "true");
      icon.setAttribute("focusable", "false");

      if (color === "fill") {
        icon.style.fill = "currentColor";
        icon.style.stroke = "none";
      } else if (color === "stroke") {
        icon.style.fill = "none";
        icon.style.stroke = "currentColor";
      }

      this.replaceChildren(this.ownerDocument.importNode(icon, true));
    } catch (error) {
      if (error && error.name === "AbortError") return;
      console.error("[ui-icon] Failed to load \"" + name + "\"", error);
      if (requestId === this.#requestId) this.replaceChildren();
    }
  }

  async #loadIcon(name, signal) {
    if (!isSafeIconName(name)) {
      throw new Error("Invalid icon name");
    }

    let promise = UiIconElement.cache.get(name);
    if (!promise) {
      promise = fetch(iconUrl(name), { signal })
        .then((response) => {
          if (!response.ok) throw new Error("HTTP " + response.status);
          return response.text();
        })
        .then((source) => parseSvg(source))
        .catch((error) => {
          UiIconElement.cache.delete(name);
          throw error;
        });
      UiIconElement.cache.set(name, promise);
    }
    return promise;
  }
}

function iconUrl(name) {
  const file = name.endsWith(".svg") ? name : name + ".svg";
  const internals = globalThis.__TAURI_INTERNALS__;
  if (internals && typeof internals.convertFileSrc === "function") {
    return internals.convertFileSrc(file, "uiicons");
  }
  return "http://uiicons.localhost/" + file.split("/").map(encodeURIComponent).join("/");
}

function isSafeIconName(name) {
  if (typeof name !== "string" || name.length === 0 || name.length > 240) return false;
  if (name.includes("..") || name.includes("\\") || name.includes("\0")) return false;
  return /^[A-Za-z0-9_.:/-]+$/.test(name);
}

function parseSvg(source) {
  const document = new DOMParser().parseFromString(source, "image/svg+xml");
  const svg = document.documentElement;
  if (
    document.querySelector("parsererror") ||
    svg.localName !== "svg" ||
    svg.namespaceURI !== "http://www.w3.org/2000/svg"
  ) {
    throw new Error("Invalid SVG");
  }

  svg.querySelectorAll("script, foreignObject, iframe, object, embed").forEach((element) => {
    element.remove();
  });

  svg.querySelectorAll("*").forEach((element) => {
    for (const attr of [...element.attributes]) {
      const attrName = attr.name.toLowerCase();
      const value = attr.value.trim();
      if (attrName.startsWith("on")) element.removeAttribute(attr.name);
      if ((attrName === "href" || attrName === "xlink:href") && !value.startsWith("#")) {
        element.removeAttribute(attr.name);
      }
    }
  });

  return svg;
}

customElements.define("__ELEMENT__", UiIconElement);
