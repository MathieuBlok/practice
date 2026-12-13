// Starter content shown to every new visitor. Replace or extend it with your own units (decks).
// A unit has subcategories (toggles in the setup screen) and items (the flashcards).
// Item image: a path relative to index.html (e.g. "img/svg/x.svg", "img/jpg/x.jpg") or a data URI.
// After changing this file, bump DATA_VERSION so browsers that already saved data receive the additions
// (missing units/items are merged in once; nothing the user edited is overwritten).
const DATA_VERSION = 3;

const svgUri = (inner) =>
  "data:image/svg+xml," + encodeURIComponent(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">${inner}</svg>`);
const item = (id, name, subcat, inner) => ({ id, name, salutation: "", subcat, image: svgUri(inner), customSrc: "" });
const swatch = (fill) => `<rect x="10" y="10" width="80" height="80" rx="12" fill="${fill}"/>`;

function createDefaultState() {
  return {
    version: DATA_VERSION,
    units: {
      "voorbeeld-vormen": {
        id: "voorbeeld-vormen",
        name: "Voorbeeld: Vormen",
        subcategories: ["Rond", "Hoekig"],
        items: [
          item("v-1", "cirkel", "Rond", '<circle cx="50" cy="50" r="40" fill="#5d8a3c"/>'),
          item("v-2", "ovaal", "Rond", '<ellipse cx="50" cy="50" rx="45" ry="28" fill="#5d8a3c"/>'),
          item("v-3", "ring", "Rond", '<circle cx="50" cy="50" r="34" fill="none" stroke="#5d8a3c" stroke-width="14"/>'),
          item("v-4", "driehoek", "Hoekig", '<polygon points="50,10 90,85 10,85" fill="#5d8a3c"/>'),
          item("v-5", "vierkant", "Hoekig", '<rect x="12" y="12" width="76" height="76" fill="#5d8a3c"/>'),
          item("v-6", "ruit", "Hoekig", '<polygon points="50,8 92,50 50,92 8,50" fill="#5d8a3c"/>')
        ]
      },
      "voorbeeld-kleuren": {
        id: "voorbeeld-kleuren",
        name: "Voorbeeld: Kleuren",
        subcategories: ["Warm", "Koel"],
        items: [
          item("k-1", "rood", "Warm", swatch("#d94b4b")),
          item("k-2", "oranje", "Warm", swatch("#e8913a")),
          item("k-3", "geel", "Warm", swatch("#e8d23a")),
          item("k-4", "blauw", "Koel", swatch("#3a7be8")),
          item("k-5", "groen", "Koel", swatch("#3aa86b")),
          item("k-6", "paars", "Koel", swatch("#8a4be8"))
        ]
      }
    }
  };
}
