import { TaskCategory } from "./types";

/** Crisp 16-bit pixel-art SVG sprites with warm dark blue-green outlines (#223832) */

export function getRunnerSvg(category: TaskCategory, done = false): string {
  const medal = done
    ? `<rect x="12" y="13" width="3" height="3" fill="#ffd23f" stroke="#223832" stroke-width="0.6"/>`
    : "";

  switch (category) {
    case "download_game":
      // Cute orange fox with white tail tip and blue scarf
      return `<svg viewBox="0 0 24 20" shape-rendering="crispEdges" class="pixel-svg">
        <!-- tail -->
        <rect x="1" y="9" width="6" height="4" fill="#e87e24"/>
        <rect x="0" y="8" width="3" height="3" fill="#fffaf0"/>
        <rect x="0" y="7" width="3" height="1" fill="#223832"/>
        <!-- body -->
        <rect x="6" y="10" width="9" height="5" fill="#e87e24"/>
        <rect x="8" y="12" width="5" height="3" fill="#fffaf0"/>
        <!-- blue scarf -->
        <rect x="11" y="9" width="5" height="2" fill="#3282c8"/>
        <rect x="9" y="10" width="3" height="2" fill="#4aa0e8"/>
        <!-- head -->
        <rect x="12" y="3" width="8" height="7" fill="#e87e24"/>
        <rect x="13" y="1" width="2" height="2" fill="#e87e24"/>
        <rect x="17" y="1" width="2" height="2" fill="#e87e24"/>
        <rect x="14" y="2" width="1" height="1" fill="#fffaf0"/>
        <rect x="17" y="2" width="1" height="1" fill="#fffaf0"/>
        <!-- muzzle & eye -->
        <rect x="16" y="7" width="5" height="3" fill="#fffaf0"/>
        <rect x="20" y="7" width="1" height="1" fill="#223832"/>
        <rect x="16" y="5" width="1.5" height="1.5" fill="#223832"/>
        <!-- legs -->
        <rect x="6" y="15" width="2" height="3" fill="#223832"/>
        <rect x="13" y="15" width="2" height="3" fill="#223832"/>
        <rect x="15" y="14" width="2" height="2" fill="#223832"/>
        ${medal}
      </svg>`;

    case "export_video":
      // White long-eared bunny with lavender scarf
      return `<svg viewBox="0 0 24 20" shape-rendering="crispEdges" class="pixel-svg">
        <!-- ears -->
        <rect x="11" y="0" width="2" height="5" fill="#ffffff"/>
        <rect x="14" y="0" width="2" height="5" fill="#ffffff"/>
        <rect x="12" y="1" width="1" height="3" fill="#f3b6c6"/>
        <rect x="14" y="1" width="1" height="3" fill="#f3b6c6"/>
        <!-- tail -->
        <rect x="4" y="11" width="3" height="3" fill="#ffffff"/>
        <!-- body -->
        <rect x="6" y="10" width="9" height="5" fill="#ffffff"/>
        <!-- lavender scarf -->
        <rect x="11" y="9" width="5" height="2" fill="#9266c8"/>
        <rect x="8" y="9" width="3" height="2" fill="#b48ee0"/>
        <!-- head -->
        <rect x="12" y="4" width="7" height="6" fill="#ffffff"/>
        <rect x="16" y="6" width="1.5" height="1.5" fill="#223832"/>
        <rect x="18" y="7" width="1" height="1" fill="#e68aa2"/>
        <!-- outline accent & feet -->
        <rect x="6" y="15" width="3" height="2" fill="#d8d2e2"/>
        <rect x="13" y="15" width="3" height="2" fill="#d8d2e2"/>
        <rect x="12" y="4" width="7" height="0.7" fill="#223832"/>
        <rect x="6" y="15" width="10" height="0.7" fill="#223832"/>
        ${medal}
      </svg>`;

    case "backup_photo":
      // Round yellow duckling with teal backpack
      return `<svg viewBox="0 0 24 20" shape-rendering="crispEdges" class="pixel-svg">
        <!-- teal backpack -->
        <rect x="5" y="8" width="4" height="6" fill="#1b8e85"/>
        <rect x="6" y="9" width="2" height="2" fill="#44b3a9"/>
        <!-- body -->
        <rect x="8" y="9" width="8" height="6" fill="#f7cf3d"/>
        <rect x="9" y="11" width="4" height="3" fill="#e6b622"/>
        <!-- head -->
        <rect x="11" y="3" width="7" height="6" fill="#f7cf3d"/>
        <rect x="13" y="2" width="3" height="1" fill="#f7cf3d"/>
        <!-- beak & eye -->
        <rect x="18" y="6" width="3" height="2" fill="#ea7b24"/>
        <rect x="15" y="5" width="1.5" height="1.5" fill="#223832"/>
        <!-- feet -->
        <rect x="9" y="15" width="3" height="2" fill="#ea7b24"/>
        <rect x="13" y="15" width="3" height="2" fill="#ea7b24"/>
        ${medal}
      </svg>`;

    case "extract_file":
      // Brown bear with parcel satchel
      return `<svg viewBox="0 0 24 20" shape-rendering="crispEdges" class="pixel-svg">
        <rect x="5" y="9" width="10" height="6" fill="#9a6238"/>
        <rect x="11" y="3" width="8" height="7" fill="#9a6238"/>
        <rect x="11" y="2" width="2" height="2" fill="#7c4a26"/>
        <rect x="17" y="2" width="2" height="2" fill="#7c4a26"/>
        <rect x="15" y="6" width="4" height="3" fill="#e2be96"/>
        <rect x="18" y="6" width="1" height="1" fill="#223832"/>
        <rect x="15" y="5" width="1.4" height="1.4" fill="#223832"/>
        <rect x="8" y="10" width="4" height="4" fill="#d9a557"/>
        <rect x="6" y="15" width="3" height="3" fill="#6b3e1e"/>
        <rect x="12" y="15" width="3" height="3" fill="#6b3e1e"/>
        ${medal}
      </svg>`;

    case "install_app":
      // Cute panda with yellow safety helmet
      return `<svg viewBox="0 0 24 20" shape-rendering="crispEdges" class="pixel-svg">
        <rect x="6" y="9" width="9" height="6" fill="#ffffff"/>
        <rect x="7" y="9" width="3" height="6" fill="#223832"/>
        <rect x="11" y="4" width="8" height="6" fill="#ffffff"/>
        <!-- yellow hard hat -->
        <rect x="10" y="2" width="10" height="2" fill="#eab81e"/>
        <rect x="12" y="1" width="6" height="1" fill="#ffd447"/>
        <!-- eye patch -->
        <rect x="15" y="5" width="2.5" height="2" fill="#223832"/>
        <rect x="16" y="5.5" width="1" height="1" fill="#ffffff"/>
        <rect x="6" y="15" width="3" height="3" fill="#223832"/>
        <rect x="12" y="15" width="3" height="3" fill="#223832"/>
        ${medal}
      </svg>`;

    case "compile_code":
      // Blue-grey cat with coder scarf
      return `<svg viewBox="0 0 24 20" shape-rendering="crispEdges" class="pixel-svg">
        <rect x="2" y="8" width="4" height="2" fill="#5b7aa6"/>
        <rect x="6" y="10" width="9" height="5" fill="#708eb8"/>
        <rect x="11" y="9" width="5" height="2" fill="#3878c4"/>
        <rect x="12" y="4" width="7" height="6" fill="#708eb8"/>
        <rect x="12" y="2" width="2" height="2" fill="#708eb8"/>
        <rect x="17" y="2" width="2" height="2" fill="#708eb8"/>
        <rect x="15" y="6" width="1.5" height="1.5" fill="#223832"/>
        <rect x="17" y="7" width="2" height="2" fill="#ffffff"/>
        <rect x="7" y="15" width="2" height="3" fill="#3e5678"/>
        <rect x="13" y="15" width="2" height="3" fill="#3e5678"/>
        ${medal}
      </svg>`;
  }
}

export function getBuildingSvg(category: TaskCategory, lit = false): string {
  const winColor = lit ? "#ffd866" : "#b9dce8";
  const party = lit
    ? `<rect x="4" y="11" width="2" height="2" fill="#ff7676"/>
       <rect x="10" y="12" width="2" height="2" fill="#ffd866"/>
       <rect x="16" y="11" width="2" height="2" fill="#6ee7b7"/>
       <rect x="22" y="12" width="2" height="2" fill="#93c5fd"/>`
    : "";

  switch (category) {
    case "download_game":
      // Cozy orange-red roof arcade with blue game controller sign
      return `<svg viewBox="0 0 32 28" shape-rendering="crispEdges" class="pixel-svg">
        <!-- roof -->
        <polygon points="2,12 16,4 30,12" fill="#d95b38" stroke="#223832" stroke-width="1"/>
        <!-- controller sign -->
        <rect x="10" y="3" width="12" height="6" rx="2" fill="#3d7cc9" stroke="#223832" stroke-width="1"/>
        <rect x="12" y="5" width="2" height="2" fill="#fff"/>
        <rect x="18" y="5" width="1" height="1" fill="#ffd866"/>
        <rect x="20" y="6" width="1" height="1" fill="#ff7676"/>
        <!-- walls -->
        <rect x="4" y="12" width="24" height="14" fill="#f5e6c8" stroke="#223832" stroke-width="1"/>
        <rect x="7" y="16" width="6" height="6" fill="${winColor}" stroke="#223832" stroke-width="1"/>
        <rect x="16" y="15" width="7" height="11" fill="#7c4a26" stroke="#223832" stroke-width="1"/>
        <rect x="18" y="17" width="3" height="4" fill="${winColor}"/>
        ${party}
      </svg>`;

    case "export_video":
      // Lilac cinema with film reel and screen
      return `<svg viewBox="0 0 32 28" shape-rendering="crispEdges" class="pixel-svg">
        <!-- film reel -->
        <circle cx="16" cy="5" r="4" fill="#6d7f8c" stroke="#223832" stroke-width="1"/>
        <circle cx="16" cy="5" r="1.2" fill="#fff"/>
        <!-- building -->
        <rect x="4" y="9" width="24" height="17" fill="#c7a9e6" stroke="#223832" stroke-width="1"/>
        <rect x="3" y="8" width="26" height="3" fill="#9266c8" stroke="#223832" stroke-width="1"/>
        <!-- marquee screen -->
        <rect x="8" y="12" width="16" height="6" fill="${lit ? "#f79c52" : "#fffaf0"}" stroke="#223832" stroke-width="1"/>
        ${lit ? `<polygon points="8,18 14,14 20,18" fill="#6c4696"/><circle cx="20" cy="14" r="1.5" fill="#ffe66d"/>` : ""}
        <!-- red curtains entrance -->
        <rect x="11" y="19" width="10" height="7" fill="#3a254d"/>
        <rect x="11" y="19" width="3" height="7" fill="#c94646"/>
        <rect x="18" y="19" width="3" height="7" fill="#c94646"/>
      </svg>`;

    case "backup_photo":
      // Glass greenhouse photo garden with retro camera sign
      return `<svg viewBox="0 0 32 28" shape-rendering="crispEdges" class="pixel-svg">
        <!-- camera sign -->
        <rect x="10" y="3" width="10" height="6" fill="#52606d" stroke="#223832" stroke-width="1"/>
        <circle cx="15" cy="6" r="2" fill="#e2f5f2" stroke="#223832" stroke-width="0.8"/>
        <!-- glass roof & walls -->
        <polygon points="4,13 16,7 28,13" fill="#a8e3dc" stroke="#223832" stroke-width="1"/>
        <rect x="5" y="13" width="22" height="13" fill="${lit ? "#e8f8c4" : "#d1f2ee"}" stroke="#223832" stroke-width="1"/>
        <line x1="12" y1="13" x2="12" y2="26" stroke="#2f7e77" stroke-width="1"/>
        <line x1="20" y1="13" x2="20" y2="26" stroke="#2f7e77" stroke-width="1"/>
        <!-- plants inside -->
        <rect x="7" y="20" width="4" height="5" fill="#46a35e"/>
        <rect x="21" y="19" width="4" height="6" fill="#46a35e"/>
        ${lit ? `<rect x="8" y="19" width="2" height="2" fill="#ffd866"/><rect x="22" y="18" width="2" height="2" fill="#ff8fab"/>` : ""}
      </svg>`;

    case "extract_file":
      return `<svg viewBox="0 0 32 28" shape-rendering="crispEdges" class="pixel-svg">
        <polygon points="2,12 16,4 30,12" fill="#9a6238" stroke="#223832" stroke-width="1"/>
        <rect x="4" y="12" width="24" height="14" fill="#e6cfa8" stroke="#223832" stroke-width="1"/>
        <rect x="10" y="16" width="12" height="10" fill="#b88450" stroke="#223832" stroke-width="1"/>
        <rect x="13" y="19" width="6" height="5" fill="${winColor}"/>
      </svg>`;

    case "install_app":
      return `<svg viewBox="0 0 32 28" shape-rendering="crispEdges" class="pixel-svg">
        <rect x="6" y="4" width="3" height="22" fill="#d9a520" stroke="#223832" stroke-width="1"/>
        <rect x="6" y="4" width="20" height="3" fill="#eab81e" stroke="#223832" stroke-width="1"/>
        <rect x="12" y="14" width="15" height="12" fill="#f3e5c8" stroke="#223832" stroke-width="1"/>
        <rect x="15" y="17" width="4" height="4" fill="${winColor}"/>
        <rect x="21" y="17" width="4" height="4" fill="${winColor}"/>
      </svg>`;

    case "compile_code":
      return `<svg viewBox="0 0 32 28" shape-rendering="crispEdges" class="pixel-svg">
        <rect x="5" y="8" width="22" height="18" fill="#dbe9f6" stroke="#223832" stroke-width="1"/>
        <rect x="4" y="6" width="24" height="3" fill="#3878c4" stroke="#223832" stroke-width="1"/>
        <rect x="9" y="12" width="14" height="6" fill="${lit ? "#7ce8a4" : "#243b55"}" stroke="#223832" stroke-width="1"/>
        <rect x="12" y="20" width="8" height="6" fill="#527aa6" stroke="#223832" stroke-width="1"/>
      </svg>`;
  }
}

export function getCategoryIconSvg(category: TaskCategory, color: string): string {
  switch (category) {
    case "download_game":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v11"/><path d="m7 11 5 5 5-5"/><path d="M5 19h14"/></svg>`;
    case "export_video":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="6" width="18" height="13" rx="2"/><path d="M3 10h18"/><path d="m8 6 2 4"/><path d="m14 6 2 4"/></svg>`;
    case "backup_photo":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8a2 2 0 0 1 2-2h2l1.5-2h5L16 6h2a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2Z"/><circle cx="12" cy="13" r="3.5"/></svg>`;
    case "extract_file":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 8 12 4l8 4v8l-8 4-8-4Z"/><path d="M12 12v8"/><path d="m4 8 8 4 8-4"/></svg>`;
    case "install_app":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.7-3.7a6 6 0 0 1-7.9 7.9l-6.9 6.9a2.1 2.1 0 0 1-3-3l6.9-6.9a6 6 0 0 1 7.9-7.9Z"/></svg>`;
    case "compile_code":
      return `<svg viewBox="0 0 24 24" fill="none" stroke="${color}" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><polyline points="8 7 3 12 8 17"/><polyline points="16 7 21 12 16 17"/><line x1="14" y1="5" x2="10" y2="19"/></svg>`;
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
