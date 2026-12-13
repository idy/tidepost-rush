addToLibrary({
  tidepost_viewport_width() {
    return window.gizletViewport.pixelWidth;
  },
  tidepost_viewport_height() {
    return window.gizletViewport.pixelHeight;
  },
  tidepost_active() {
    return Number(window.gizletInput.active());
  },
  tidepost_chinese() {
    return Number(/^zh(?:-|$)/i.test(navigator.language));
  },
  tidepost_load__deps: ["$stringToUTF8", "$lengthBytesUTF8"],
  tidepost_load(buffer, capacity) {
    const text = window.gizletInput.storage.getItem("tidepost-rush") ?? "";
    if (capacity <= 0) return 0;
    if (lengthBytesUTF8(text) >= capacity) {
      HEAPU8[buffer] = 0;
      return 0;
    }
    return stringToUTF8(text, buffer, capacity);
  },
  tidepost_save__deps: ["$UTF8ToString"],
  tidepost_save(text) {
    window.gizletInput.storage.setItem("tidepost-rush", UTF8ToString(text));
  },
});
