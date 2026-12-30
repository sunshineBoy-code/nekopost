import { TaskCategory } from "./types";

/**
 * High-detail 16-bit pixel-art SVG sprites with warm dark blue-green outlines (#223832),
 * soft ground shadows, highlights, and expressive details.
 */

export function getRunnerSvg(
  category: TaskCategory,
  done = false,
  sourceApp?: string,
  runnerOverride?: string
): string {
  const medal = done
    ? `<rect x="15" y="16" width="4" height="4" fill="#ffd23f" stroke="#223832" stroke-width="0.8"/>
       <rect x="16" y="17" width="1.5" height="1.5" fill="#fff8c9"/>`
    : "";
  const shadow = `<ellipse cx="16" cy="23.5" rx="9" ry="2" fill="rgba(20, 42, 34, 0.28)"/>`;

  const effectiveCat: TaskCategory =
    runnerOverride === "cat"
      ? "build"
      : runnerOverride === "bunny"
      ? "test"
      : runnerOverride === "bear"
      ? "deps"
      : runnerOverride === "panda"
      ? "index"
      : runnerOverride === "fox"
      ? "run"
      : category;

  switch (effectiveCat) {
    case "build": {
      const isIdea = sourceApp === "IntelliJ IDEA";
      const scarf = isIdea ? "#d63f6e" : "#2b8ae2";
      const scarfLight = isIdea ? "#f4799e" : "#66b6ff";
      return `<svg viewBox="0 0 32 26" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- fluffy curved tail -->
        <rect x="2" y="10" width="5" height="3" fill="#5e7ca6"/>
        <rect x="1" y="8" width="3" height="3" fill="#7c9ac4"/>
        <rect x="4" y="12" width="4" height="2" fill="#4b668c"/>
        <!-- body with shading -->
        <rect x="7" y="12" width="12" height="7" fill="#708eb8"/>
        <rect x="7" y="11" width="11" height="1" fill="#223832"/>
        <rect x="9" y="15" width="7" height="4" fill="#b8cde6"/>
        <!-- little coder satchel -->
        <rect x="9" y="13" width="5" height="4" fill="#a86b3e"/>
        <rect x="10" y="14" width="3" height="2" fill="#d9a557"/>
        <rect x="9" y="13" width="5" height="0.8" fill="#223832"/>
        <!-- IDE scarf flowing back -->
        <rect x="14" y="11" width="7" height="3" fill="${scarf}"/>
        <rect x="10" y="11" width="4" height="2" fill="${scarfLight}"/>
        <rect x="8" y="12" width="3" height="2" fill="${scarf}"/>
        <!-- head & ears -->
        <rect x="15" y="4" width="10" height="8" fill="#708eb8"/>
        <rect x="16" y="5" width="8" height="2" fill="#89a8d1"/>
        <rect x="15" y="1" width="3" height="3" fill="#708eb8"/>
        <rect x="22" y="1" width="3" height="3" fill="#708eb8"/>
        <rect x="16" y="2" width="1.5" height="2" fill="#f3b6c6"/>
        <rect x="23" y="2" width="1.5" height="2" fill="#f3b6c6"/>
        <rect x="15" y="3.5" width="10" height="0.8" fill="#223832"/>
        <!-- muzzle, blush & bright eye -->
        <rect x="21" y="8" width="5" height="4" fill="#ffffff"/>
        <rect x="25" y="8" width="1.5" height="1.5" fill="#e68aa2"/>
        <rect x="21" y="6" width="2" height="2" fill="#223832"/>
        <rect x="21" y="6" width="0.8" height="0.8" fill="#ffffff"/>
        <!-- sprinting legs -->
        <rect x="7" y="19" width="3" height="4" fill="#445c7d"/>
        <rect x="16" y="19" width="3" height="4" fill="#445c7d"/>
        <rect x="19" y="17" width="3" height="3" fill="#445c7d"/>
        ${medal}
      </svg>`;
    }

    case "test":
      // Expressive white long-eared bunny with lavender scarf & satchel
      return `<svg viewBox="0 0 32 26" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- long bunny ears -->
        <rect x="14" y="0" width="3" height="7" fill="#ffffff"/>
        <rect x="18" y="0" width="3" height="7" fill="#ffffff"/>
        <rect x="15" y="1" width="1.5" height="5" fill="#f4b6c8"/>
        <rect x="19" y="1" width="1.5" height="5" fill="#f4b6c8"/>
        <rect x="14" y="0" width="3" height="0.8" fill="#223832"/>
        <rect x="18" y="0" width="3" height="0.8" fill="#223832"/>
        <!-- fluffy round tail -->
        <rect x="4" y="13" width="4" height="4" fill="#ffffff"/>
        <rect x="4" y="16" width="4" height="1" fill="#d9d2e6"/>
        <!-- body -->
        <rect x="7" y="12" width="12" height="7" fill="#ffffff"/>
        <rect x="8" y="17" width="10" height="2" fill="#e5dfef"/>
        <rect x="10" y="13" width="4" height="4" fill="#c79a63"/>
        <!-- lavender scarf -->
        <rect x="14" y="11" width="7" height="3" fill="#8e62c4"/>
        <rect x="10" y="11" width="4" height="2" fill="#b48ee0"/>
        <rect x="8" y="12" width="3" height="2" fill="#8e62c4"/>
        <!-- head -->
        <rect x="15" y="5" width="10" height="7" fill="#ffffff"/>
        <rect x="15" y="5" width="10" height="0.8" fill="#223832"/>
        <rect x="21" y="7" width="2" height="2" fill="#223832"/>
        <rect x="21" y="7" width="0.8" height="0.8" fill="#ffffff"/>
        <rect x="24" y="8.5" width="2" height="1.5" fill="#ef8ba6"/>
        <rect x="20" y="9.5" width="2" height="1" fill="#f7c8d6"/>
        <!-- feet -->
        <rect x="7" y="19" width="4" height="3" fill="#d5cee2"/>
        <rect x="16" y="19" width="4" height="3" fill="#d5cee2"/>
        <rect x="7" y="21.5" width="4" height="0.8" fill="#223832"/>
        <rect x="16" y="21.5" width="4" height="0.8" fill="#223832"/>
        ${medal}
      </svg>`;

    case "deps":
      // Warm brown bear with golden parcel backpack
      return `<svg viewBox="0 0 32 26" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- backpack -->
        <rect x="5" y="10" width="5" height="7" fill="#d9a557"/>
        <rect x="6" y="11" width="3" height="2" fill="#f2ca80"/>
        <rect x="5" y="10" width="5" height="0.8" fill="#223832"/>
        <!-- body -->
        <rect x="8" y="11" width="12" height="8" fill="#9a6238"/>
        <rect x="10" y="15" width="7" height="4" fill="#bd8352"/>
        <!-- head & round ears -->
        <rect x="14" y="4" width="11" height="8" fill="#9a6238"/>
        <rect x="14" y="2" width="3" height="3" fill="#7c4a26"/>
        <rect x="22" y="2" width="3" height="3" fill="#7c4a26"/>
        <rect x="15" y="3" width="1.5" height="1.5" fill="#d9a579"/>
        <rect x="23" y="3" width="1.5" height="1.5" fill="#d9a579"/>
        <!-- muzzle & eye -->
        <rect x="20" y="7" width="6" height="4" fill="#e5c39c"/>
        <rect x="24" y="7" width="2" height="1.5" fill="#223832"/>
        <rect x="20" y="6" width="1.8" height="1.8" fill="#223832"/>
        <rect x="20" y="6" width="0.7" height="0.7" fill="#ffffff"/>
        <!-- legs -->
        <rect x="8" y="19" width="4" height="4" fill="#6b3e1e"/>
        <rect x="16" y="19" width="4" height="4" fill="#6b3e1e"/>
        ${medal}
      </svg>`;

    case "index":
      // Cute panda with glossy yellow safety helmet
      return `<svg viewBox="0 0 32 26" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- body -->
        <rect x="7" y="12" width="12" height="7" fill="#ffffff"/>
        <rect x="9" y="12" width="4" height="7" fill="#263832"/>
        <rect x="7" y="18" width="12" height="1" fill="#d8deda"/>
        <!-- head -->
        <rect x="15" y="5" width="10" height="8" fill="#ffffff"/>
        <rect x="15" y="12" width="10" height="0.8" fill="#223832"/>
        <!-- glossy yellow hard hat -->
        <rect x="13" y="3" width="13" height="2.5" fill="#eab81e"/>
        <rect x="15" y="1" width="9" height="2.5" fill="#ffd447"/>
        <rect x="17" y="1.5" width="3" height="1" fill="#fff5b8"/>
        <rect x="13" y="3" width="13" height="0.7" fill="#223832"/>
        <!-- panda eye patch & nose -->
        <rect x="20" y="6.5" width="3.5" height="2.8" fill="#223832"/>
        <rect x="21.5" y="7" width="1.2" height="1.2" fill="#ffffff"/>
        <rect x="24.5" y="8.5" width="1.5" height="1.2" fill="#223832"/>
        <!-- legs -->
        <rect x="8" y="19" width="3.5" height="4" fill="#263832"/>
        <rect x="16" y="19" width="3.5" height="4" fill="#263832"/>
        ${medal}
      </svg>`;

    case "run":
      // Cute orange fox with white tail tip and blue scarf
      return `<svg viewBox="0 0 32 26" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- big fluffy tail -->
        <rect x="1" y="11" width="8" height="5" fill="#e87e24"/>
        <rect x="0" y="10" width="4" height="4" fill="#fffaf0"/>
        <rect x="0" y="9.5" width="4" height="0.8" fill="#223832"/>
        <!-- body -->
        <rect x="8" y="12" width="11" height="7" fill="#e87e24"/>
        <rect x="10" y="15" width="7" height="4" fill="#fffaf0"/>
        <!-- blue scarf -->
        <rect x="14" y="11" width="7" height="3" fill="#2e7ec4"/>
        <rect x="10" y="11" width="4" height="2" fill="#52a6ed"/>
        <!-- head & pointed ears -->
        <rect x="15" y="4" width="10" height="8" fill="#e87e24"/>
        <rect x="16" y="1" width="3" height="3" fill="#e87e24"/>
        <rect x="22" y="1" width="3" height="3" fill="#e87e24"/>
        <rect x="17" y="2" width="1.5" height="2" fill="#fffaf0"/>
        <rect x="23" y="2" width="1.5" height="2" fill="#fffaf0"/>
        <!-- white muzzle & eye -->
        <rect x="20" y="8" width="7" height="4" fill="#fffaf0"/>
        <rect x="26" y="8" width="1.8" height="1.5" fill="#223832"/>
        <rect x="21" y="6" width="2" height="2" fill="#223832"/>
        <rect x="21" y="6" width="0.8" height="0.8" fill="#ffffff"/>
        <!-- legs -->
        <rect x="8" y="19" width="3" height="4" fill="#223832"/>
        <rect x="16" y="19" width="3" height="4" fill="#223832"/>
        <rect x="19" y="17" width="3" height="3" fill="#223832"/>
        ${medal}
      </svg>`;
  }
}

export function getBuildingSvg(
  category: TaskCategory,
  lit = false,
  sourceApp?: string
): string {
  const winColor = lit ? "#ffe074" : "#b8dce8";
  const party = lit
    ? `<rect x="6" y="13" width="2.5" height="2.5" fill="#ff7676"/>
       <rect x="13" y="14" width="2.5" height="2.5" fill="#ffd866"/>
       <rect x="21" y="13" width="2.5" height="2.5" fill="#6ee7b7"/>
       <rect x="29" y="14" width="2.5" height="2.5" fill="#93c5fd"/>`
    : "";
  const shadow = `<ellipse cx="20" cy="34.5" rx="16" ry="2.5" fill="rgba(20, 42, 34, 0.3)"/>`;

  switch (category) {
    case "build": {
      const isIdea = sourceApp === "IntelliJ IDEA";
      const roof = isIdea ? "#d63f6e" : "#2b8ae2";
      const roofLight = isIdea ? "#f06a94" : "#5caef5";
      const wall = isIdea ? "#faeef2" : "#e6f1fa";
      const door = isIdea ? "#9e3c5c" : "#426c96";
      const signText = isIdea ? "IJ" : "VS";
      return `<svg viewBox="0 0 40 36" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- roof sign -->
        <rect x="13" y="2" width="14" height="7" rx="1" fill="${roof}" stroke="#223832" stroke-width="1"/>
        <text x="20" y="7.5" text-anchor="middle" font-size="5.5" font-weight="900" font-family="Consolas,monospace" fill="#ffffff">${signText}</text>
        <!-- sloped roof -->
        <rect x="4" y="9" width="32" height="4" fill="${roof}" stroke="#223832" stroke-width="1"/>
        <rect x="5" y="9.5" width="30" height="1.5" fill="${roofLight}"/>
        <!-- lab body -->
        <rect x="6" y="13" width="28" height="20" fill="${wall}" stroke="#223832" stroke-width="1"/>
        <!-- glowing code terminal window -->
        <rect x="10" y="16" width="20" height="8" fill="${lit ? "#24473a" : "#1f3246"}" stroke="#223832" stroke-width="1"/>
        <rect x="12" y="18" width="7" height="1.5" fill="${lit ? "#7ce8a4" : "#66b6ff"}"/>
        <rect x="12" y="21" width="12" height="1.5" fill="${lit ? "#ffd866" : "#93c5fd"}"/>
        <!-- door -->
        <rect x="16" y="25" width="8" height="8" fill="${door}" stroke="#223832" stroke-width="1"/>
        <rect x="21" y="28.5" width="1.5" height="1.5" fill="#ffd866"/>
        ${party}
      </svg>`;
    }

    case "test":
      return `<svg viewBox="0 0 40 36" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- film/test emblem -->
        <circle cx="20" cy="6" r="4.5" fill="#718494" stroke="#223832" stroke-width="1"/>
        <circle cx="20" cy="6" r="1.6" fill="#fffaf0"/>
        <!-- cornice & body -->
        <rect x="4" y="10" width="32" height="3.5" fill="#8e62c4" stroke="#223832" stroke-width="1"/>
        <rect x="5" y="13" width="30" height="20" fill="#d3baf0" stroke="#223832" stroke-width="1"/>
        <!-- marquee screen -->
        <rect x="10" y="16" width="20" height="7" fill="${lit ? "#f79c52" : "#fffaf0"}" stroke="#223832" stroke-width="1"/>
        ${lit ? `<polygon points="10,23 17,18 24,23" fill="#6c4696"/><circle cx="25" cy="18.5" r="1.8" fill="#ffe66d"/>` : `<rect x="13" y="18.5" width="14" height="1.5" fill="#b48ee0"/>`}
        <!-- red curtains entrance -->
        <rect x="14" y="24" width="12" height="9" fill="#3a254d"/>
        <rect x="14" y="24" width="3.5" height="9" fill="#cf4a4a"/>
        <rect x="22.5" y="24" width="3.5" height="9" fill="#cf4a4a"/>
        ${party}
      </svg>`;

    case "deps":
      return `<svg viewBox="0 0 40 36" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <polygon points="3,15 20,5 37,15" fill="#a86b3e" stroke="#223832" stroke-width="1"/>
        <polygon points="7,14 20,7 33,14" fill="#c48554"/>
        <rect x="6" y="15" width="28" height="18" fill="#ebd6b0" stroke="#223832" stroke-width="1"/>
        <rect x="13" y="20" width="14" height="13" fill="#b88450" stroke="#223832" stroke-width="1"/>
        <rect x="16" y="23" width="8" height="6" fill="${winColor}" stroke="#223832" stroke-width="0.8"/>
        ${party}
      </svg>`;

    case "index":
      return `<svg viewBox="0 0 40 36" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <!-- crane tower -->
        <rect x="7" y="4" width="4" height="29" fill="#d9a520" stroke="#223832" stroke-width="1"/>
        <rect x="7" y="4" width="24" height="3.5" fill="#f0c33c" stroke="#223832" stroke-width="1"/>
        <line x1="27" y1="7.5" x2="27" y2="15" stroke="#223832" stroke-width="1.2"/>
        <!-- workshop -->
        <rect x="14" y="16" width="20" height="17" fill="#f6ead0" stroke="#223832" stroke-width="1"/>
        <rect x="13" y="14" width="22" height="3" fill="#c59310" stroke="#223832" stroke-width="1"/>
        <rect x="17" y="20" width="5" height="5" fill="${winColor}" stroke="#223832" stroke-width="0.8"/>
        <rect x="25" y="20" width="5" height="5" fill="${winColor}" stroke="#223832" stroke-width="0.8"/>
        <rect x="21" y="27" width="6" height="6" fill="#8b6633" stroke="#223832" stroke-width="0.8"/>
        ${party}
      </svg>`;

    case "run":
      return `<svg viewBox="0 0 40 36" shape-rendering="crispEdges" class="pixel-svg">
        ${shadow}
        <polygon points="3,15 20,5 37,15" fill="#d95b38" stroke="#223832" stroke-width="1"/>
        <rect x="13" y="4" width="14" height="7" rx="2" fill="#3d7cc9" stroke="#223832" stroke-width="1"/>
        <rect x="15" y="6" width="3" height="3" fill="#fff"/>
        <rect x="22" y="6" width="1.5" height="1.5" fill="#ffd866"/>
        <rect x="24" y="8" width="1.5" height="1.5" fill="#ff7676"/>
        <rect x="6" y="15" width="28" height="18" fill="#f7e9ce" stroke="#223832" stroke-width="1"/>
        <rect x="9" y="19" width="8" height="7" fill="${winColor}" stroke="#223832" stroke-width="1"/>
        <rect x="21" y="18" width="9" height="15" fill="#7c4a26" stroke="#223832" stroke-width="1"/>
        <rect x="23" y="20" width="5" height="5" fill="${winColor}"/>
        ${party}
      </svg>`;
  }
}

export function getCategoryIconSvg(category: TaskCategory, color: string): string {
  switch (category) {
    case "build":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><polyline points="8 7 3 12 8 17"/><polyline points="16 7 21 12 16 17"/><line x1="14" y1="5" x2="10" y2="19"/></svg>`;
    case "test":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 3h6"/><path d="M10 3v6.5L5.5 18a2 2 0 0 0 1.7 3h9.6a2 2 0 0 0 1.7-3L14 9.5V3"/><path d="M8.5 14h7"/></svg>`;
    case "deps":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8 12 4l8 4v8l-8 4-8-4Z"/><path d="M12 12v8"/><path d="m4 8 8 4 8-4"/></svg>`;
    case "index":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>`;
    case "run":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>`;
  }
}

export const FLAG_SVG = `<svg viewBox="0 0 16 20" shape-rendering="crispEdges" class="pixel-svg">
  <rect x="2" y="1" width="2" height="18" fill="#52463a"/>
  <rect x="4" y="2" width="3" height="3" fill="#223832"/>
  <rect x="7" y="2" width="3" height="3" fill="#ffffff"/>
  <rect x="10" y="2" width="3" height="3" fill="#223832"/>
  <rect x="4" y="5" width="3" height="3" fill="#ffffff"/>
  <rect x="7" y="5" width="3" height="3" fill="#223832"/>
  <rect x="10" y="5" width="3" height="3" fill="#ffffff"/>
  <rect x="4" y="8" width="3" height="3" fill="#223832"/>
  <rect x="7" y="8" width="3" height="3" fill="#ffffff"/>
  <rect x="10" y="8" width="3" height="3" fill="#223832"/>
</svg>`;
