// Types for pa-sound.js, the brand's sounds (the brand ships the script without them).
export declare const SOUNDS: Readonly<Record<string, { class: string; ms: number }>>;
export declare function renderSound(spec: unknown, sampleRate: number): Float32Array;
export declare function configure(settings?: { effects?: boolean; signals?: boolean; volume?: number }): void;
export declare function unlock(): AudioContext | null;
export declare function play(name: string, options?: { force?: boolean }): boolean;
