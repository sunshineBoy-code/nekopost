/** Multi-style Web Audio API synthesizer for NekoPost completion & failure alerts */
import type { SoundStyle } from "./types";

let audioCtx: AudioContext | null = null;

function getAudioContext(): AudioContext | null {
  const AudioCtx =
    window.AudioContext ||
    (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  if (!AudioCtx) return null;
  if (!audioCtx) audioCtx = new AudioCtx();
  if (audioCtx.state === "suspended") {
    audioCtx.resume().catch(() => {});
  }
  return audioCtx;
}

export function playVictoryChime(
  allDone = false,
  volume = 80,
  style: SoundStyle = "8bit"
): void {
  try {
    const vol = Math.max(0, Math.min(100, volume)) / 100;
    if (vol <= 0) return;
    const ctx = getAudioContext();
    if (!ctx) return;

    const now = ctx.currentTime;

    if (style === "chime") {
      // Crisp wind-chime bell harmonics (A5 - D6 - E6 - A6)
      const notes = allDone ? [880, 1174.66, 1318.51, 1760] : [880, 1174.66, 1318.51];
      notes.forEach((freq, idx) => {
        const start = now + idx * 0.11;
        const osc = ctx.createOscillator();
        const over = ctx.createOscillator();
        const gain = ctx.createGain();
        const overGain = ctx.createGain();

        osc.type = "sine";
        osc.frequency.setValueAtTime(freq, start);
        over.type = "sine";
        over.frequency.setValueAtTime(freq * 2, start);

        gain.gain.setValueAtTime(0.001, start);
        gain.gain.exponentialRampToValueAtTime(0.14 * vol, start + 0.01);
        gain.gain.exponentialRampToValueAtTime(0.0008, start + 0.55);

        overGain.gain.setValueAtTime(0.001, start);
        overGain.gain.exponentialRampToValueAtTime(0.04 * vol, start + 0.01);
        overGain.gain.exponentialRampToValueAtTime(0.0008, start + 0.3);

        osc.connect(gain);
        over.connect(overGain);
        overGain.connect(gain);
        gain.connect(ctx.destination);

        osc.start(start);
        over.start(start);
        osc.stop(start + 0.58);
        over.stop(start + 0.32);
      });
      return;
    }

    if (style === "marimba") {
      // Warm soft wooden marimba plucks (G4 - B4 - D5 - G5)
      const notes = allDone ? [392.0, 493.88, 587.33, 783.99] : [392.0, 493.88, 587.33];
      notes.forEach((freq, idx) => {
        const start = now + idx * 0.095;
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = "sine";
        osc.frequency.setValueAtTime(freq, start);

        gain.gain.setValueAtTime(0.001, start);
        gain.gain.exponentialRampToValueAtTime(0.18 * vol, start + 0.008);
        gain.gain.exponentialRampToValueAtTime(0.001, start + 0.22);

        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(start);
        osc.stop(start + 0.24);
      });
      return;
    }

    // Default "8bit": cheerful pixel-game major arpeggio (C5 - E5 - G5 - C6 - E6)
    const notes = allDone
      ? [523.25, 659.25, 783.99, 1046.5, 1318.51]
      : [523.25, 659.25, 783.99];

    notes.forEach((freq, idx) => {
      const start = now + idx * 0.085;
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "triangle";
      osc.frequency.setValueAtTime(freq, start);

      gain.gain.setValueAtTime(0.001, start);
      gain.gain.exponentialRampToValueAtTime(0.16 * vol, start + 0.015);
      gain.gain.exponentialRampToValueAtTime(0.001, start + 0.24);

      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(start);
      osc.stop(start + 0.26);
    });
  } catch {
    // Ignore audio policy errors silently
  }
}

/** Gentle descending tone to alert the developer when a build/test fails */
export function playFailureTone(
  volume = 80,
  style: SoundStyle = "8bit"
): void {
  try {
    const vol = Math.max(0, Math.min(100, volume)) / 100;
    if (vol <= 0) return;
    const ctx = getAudioContext();
    if (!ctx) return;

    const now = ctx.currentTime;

    if (style === "chime") {
      const notes = [440.0, 349.23];
      notes.forEach((freq, idx) => {
        const start = now + idx * 0.16;
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = "sine";
        osc.frequency.setValueAtTime(freq, start);
        gain.gain.setValueAtTime(0.001, start);
        gain.gain.exponentialRampToValueAtTime(0.11 * vol, start + 0.015);
        gain.gain.exponentialRampToValueAtTime(0.001, start + 0.38);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(start);
        osc.stop(start + 0.4);
      });
      return;
    }

    if (style === "marimba") {
      const notes = [293.66, 220.0];
      notes.forEach((freq, idx) => {
        const start = now + idx * 0.14;
        const osc = ctx.createOscillator();
        const gain = ctx.createGain();
        osc.type = "triangle";
        osc.frequency.setValueAtTime(freq, start);
        gain.gain.setValueAtTime(0.001, start);
        gain.gain.exponentialRampToValueAtTime(0.14 * vol, start + 0.01);
        gain.gain.exponentialRampToValueAtTime(0.001, start + 0.24);
        osc.connect(gain);
        gain.connect(ctx.destination);
        osc.start(start);
        osc.stop(start + 0.26);
      });
      return;
    }

    // Default "8bit": soft descending minor interval (E4 -> C4 -> A3)
    const notes = [329.63, 261.63, 220.0];
    notes.forEach((freq, idx) => {
      const start = now + idx * 0.12;
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = "sawtooth";
      osc.frequency.setValueAtTime(freq, start);

      gain.gain.setValueAtTime(0.001, start);
      gain.gain.exponentialRampToValueAtTime(0.09 * vol, start + 0.02);
      gain.gain.exponentialRampToValueAtTime(0.001, start + 0.26);

      osc.connect(gain);
      gain.connect(ctx.destination);
      osc.start(start);
      osc.stop(start + 0.28);
    });
  } catch {
    // Ignore audio policy errors silently
  }
}
