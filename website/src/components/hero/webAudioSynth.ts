// Lightweight browser Web Audio synthesizer for the simulated iPhone Music app.
// Responds in real time to Control Hub PC volume slider, mute switch, and playback state.

export interface TrackSpec {
  id: string;
  title: string;
  artist: string;
  gradient: string;
  notesHz: number[];
  stepMs: number;
}

export const SIM_TRACKS: TrackSpec[] = [
  {
    id: 'midnight',
    title: 'Midnight City (Lo-Fi)',
    artist: 'iDock Studio · AAC-ELD 48 kHz',
    gradient: 'from-rose-500 via-pink-500 to-indigo-600',
    notesHz: [261.63, 329.63, 392.0, 493.88, 392.0, 329.63],
    stepMs: 420,
  },
  {
    id: 'saigon',
    title: 'Saigon Rain',
    artist: 'Apple Music · Stereo WASAPI',
    gradient: 'from-sky-500 via-indigo-500 to-violet-600',
    notesHz: [293.66, 349.23, 440.0, 523.25, 440.0, 349.23],
    stepMs: 480,
  },
  {
    id: 'titanium',
    title: 'Titanium Breeze',
    artist: 'Spatial Chill · AirPlay 2',
    gradient: 'from-emerald-400 via-teal-500 to-cyan-600',
    notesHz: [220.0, 261.63, 329.63, 392.0, 440.0, 329.63],
    stepMs: 390,
  },
];

class PhoneMusicAudioEngine {
  private ctx: AudioContext | null = null;
  private master: GainNode | null = null;
  private timer: number | null = null;
  private step = 0;

  private ensureContext(): AudioContext | null {
    if (typeof window === 'undefined') return null;
    const Ctor = window.AudioContext || (window as unknown as { webkitAudioContext?: typeof AudioContext }).webkitAudioContext;
    if (!Ctor) return null;
    if (!this.ctx) {
      this.ctx = new Ctor();
      this.master = this.ctx.createGain();
      this.master.gain.value = 0;
      this.master.connect(this.ctx.destination);
    }
    return this.ctx;
  }

  public sync(active: boolean, volume01: number, track: TrackSpec) {
    if (!active || volume01 <= 0.005) {
      if (this.timer) {
        window.clearInterval(this.timer);
        this.timer = null;
      }
      if (this.master && this.ctx) {
        this.master.gain.setTargetAtTime(0, this.ctx.currentTime, 0.04);
      }
      return;
    }

    const ctx = this.ensureContext();
    if (!ctx || !this.master) return;
    if (ctx.state === 'suspended') {
      void ctx.resume().catch(() => {});
    }

    // Keep peak comfortable (~0.18 max gain) so speaker preview is pleasant
    this.master.gain.setTargetAtTime(Math.min(0.18, volume01 * 0.18), ctx.currentTime, 0.05);

    if (this.timer) {
      window.clearInterval(this.timer);
      this.timer = null;
    }

    const playNote = () => {
      if (!this.ctx || !this.master || this.ctx.state !== 'running') return;
      const now = this.ctx.currentTime;
      const osc = this.ctx.createOscillator();
      const env = this.ctx.createGain();
      const freq = track.notesHz[this.step % track.notesHz.length];
      this.step += 1;

      osc.type = 'sine';
      osc.frequency.setValueAtTime(freq, now);

      env.gain.setValueAtTime(0.001, now);
      env.gain.exponentialRampToValueAtTime(0.42, now + 0.04);
      env.gain.exponentialRampToValueAtTime(0.001, now + (track.stepMs / 1000) * 0.92);

      osc.connect(env);
      env.connect(this.master);
      osc.start(now);
      osc.stop(now + track.stepMs / 1000);
    };

    playNote();
    this.timer = window.setInterval(playNote, track.stepMs);
  }

  public stop() {
    if (this.timer) {
      window.clearInterval(this.timer);
      this.timer = null;
    }
    if (this.ctx) {
      void this.ctx.close().catch(() => {});
      this.ctx = null;
      this.master = null;
    }
  }
}

export const musicAudioEngine = new PhoneMusicAudioEngine();
