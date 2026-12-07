// Background effects: a flowing aurora (WebGL, rendered at low resolution) and floating end-crystal shards
// (canvas 2D). Everything pauses while the window is hidden or a game is running, so Minecraft gets the GPU.

const FRAG = `
precision mediump float;
uniform vec2 uRes;
uniform float uTime;
uniform vec2 uMouse;
uniform float uLevel;
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  float a = hash(i), b = hash(i + vec2(1.0, 0.0)), c = hash(i + vec2(0.0, 1.0)), d = hash(i + vec2(1.0, 1.0));
  vec2 u = f * f * (3.0 - 2.0 * f);
  return mix(a, b, u.x) + (c - a) * u.y * (1.0 - u.x) + (d - b) * u.x * u.y;
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  mat2 m = mat2(1.6, 1.2, -1.2, 1.6);
  for (int i = 0; i < 5; i++) { v += a * noise(p); p = m * p; a *= 0.5; }
  return v;
}
void main() {
  vec2 uv = gl_FragCoord.xy / uRes;
  vec2 p = (gl_FragCoord.xy - 0.5 * uRes) / uRes.y;
  float t = uTime * 0.035;
  vec2 q = vec2(fbm(p * 1.3 + vec2(0.0, t)), fbm(p * 1.3 + vec2(5.2, -t)));
  vec2 r = vec2(fbm(p * 1.7 + 3.0 * q + vec2(1.7, 9.2) + t * 1.4), fbm(p * 1.7 + 3.0 * q + vec2(8.3, 2.8) - t));
  float f = fbm(p * 1.1 + 2.4 * r);
  vec3 deep = vec3(0.018, 0.012, 0.045);
  vec3 violet = vec3(0.42, 0.16, 0.92);
  vec3 magenta = vec3(0.92, 0.20, 0.74);
  vec3 cyan = vec3(0.10, 0.70, 0.95);
  vec3 col = mix(deep, violet, smoothstep(0.22, 0.92, f));
  col = mix(col, magenta, smoothstep(0.55, 1.05, r.x) * 0.55);
  col = mix(col, cyan, smoothstep(0.62, 1.10, q.y) * 0.40);
  float band = sin(p.x * 2.2 + f * 3.0 + t * 8.0) * 0.5 + 0.5;
  col += vec3(0.30, 0.12, 0.50) * band * smoothstep(1.0, -0.3, uv.y) * 0.18;
  float m = length(p - uMouse);
  col += vec3(0.55, 0.32, 1.0) * 0.07 / (1.0 + m * m * 10.0);
  float vig = smoothstep(1.35, 0.15, length(p * vec2(0.85, 1.15)));
  col *= (0.42 + 0.58 * vig) * uLevel;
  gl_FragColor = vec4(col, 1.0);
}`;

const VERT = 'attribute vec2 a; void main() { gl_Position = vec4(a, 0.0, 1.0); }';

export class Background {
  constructor() {
    this.aurora = document.getElementById('bg-aurora');
    this.particlesCanvas = document.getElementById('bg-particles');
    this.glow = document.getElementById('bg-glow');
    this.level = 'full';
    this.paused = false;
    this.mouse = { x: 0.5, y: 0.5, tx: 0.5, ty: 0.5 };
    this.start = performance.now();
    this.last = 0;
    this.particles = [];
    this.streaks = [];
    this.gl = this.initGl();
    this.ctx = this.particlesCanvas.getContext('2d');
    this.sprite = this.makeSprite();
    this.resize();
    window.addEventListener('resize', () => this.resize());
    window.addEventListener('pointermove', (e) => {
      this.mouse.tx = e.clientX / window.innerWidth;
      this.mouse.ty = e.clientY / window.innerHeight;
      if (this.level !== 'off') this.glow.style.transform = `translate3d(${e.clientX}px, ${e.clientY}px, 0)`;
    });
    document.addEventListener('visibilitychange', () => this.kick());
    this.frame = this.frame.bind(this);
    requestAnimationFrame(this.frame);
  }

  initGl() {
    const gl = this.aurora.getContext('webgl', { antialias: false, alpha: false, depth: false, powerPreference: 'low-power', preserveDrawingBuffer: false });
    if (!gl) return null;
    const compile = (type, src) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
      return s;
    };
    try {
      const prog = gl.createProgram();
      gl.attachShader(prog, compile(gl.VERTEX_SHADER, VERT));
      gl.attachShader(prog, compile(gl.FRAGMENT_SHADER, FRAG));
      gl.linkProgram(prog);
      if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(prog));
      gl.useProgram(prog);
      const buf = gl.createBuffer();
      gl.bindBuffer(gl.ARRAY_BUFFER, buf);
      gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
      const loc = gl.getAttribLocation(prog, 'a');
      gl.enableVertexAttribArray(loc);
      gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);
      this.u = {
        res: gl.getUniformLocation(prog, 'uRes'),
        time: gl.getUniformLocation(prog, 'uTime'),
        mouse: gl.getUniformLocation(prog, 'uMouse'),
        level: gl.getUniformLocation(prog, 'uLevel'),
      };
      return gl;
    } catch (e) {
      console.warn('aurora disabled:', e);
      return null;
    }
  }

  makeSprite() {
    const c = document.createElement('canvas');
    c.width = c.height = 64;
    const g = c.getContext('2d');
    const grad = g.createRadialGradient(32, 32, 0, 32, 32, 32);
    grad.addColorStop(0, 'rgba(255,255,255,0.95)');
    grad.addColorStop(0.18, 'rgba(255,255,255,0.45)');
    grad.addColorStop(0.5, 'rgba(255,255,255,0.08)');
    grad.addColorStop(1, 'rgba(255,255,255,0)');
    g.fillStyle = grad;
    g.fillRect(0, 0, 64, 64);
    return c;
  }

  resize() {
    const w = window.innerWidth;
    const h = window.innerHeight;
    // The aurora is soft anyway: a third of the pixels is plenty and keeps the GPU cool.
    const scale = this.level === 'full' ? 0.4 : 0.28;
    this.aurora.width = Math.max(64, Math.round(w * scale));
    this.aurora.height = Math.max(64, Math.round(h * scale));
    this.particlesCanvas.width = w;
    this.particlesCanvas.height = h;
    if (this.gl) this.gl.viewport(0, 0, this.aurora.width, this.aurora.height);
    this.seed();
  }

  seed() {
    const area = window.innerWidth * window.innerHeight;
    const n = this.level === 'full' ? Math.min(70, Math.round(area / 22000)) : this.level === 'reduced' ? 22 : 0;
    const colors = ['#c08bff', '#ff6fe0', '#6fe8ff', '#e9d6ff'];
    this.particles = Array.from({ length: n }, () => this.spawn(colors, true));
  }

  spawn(colors = ['#c08bff', '#ff6fe0', '#6fe8ff', '#e9d6ff'], anywhere = false) {
    const z = 0.25 + Math.random() * 0.75;
    return {
      x: Math.random() * window.innerWidth,
      y: anywhere ? Math.random() * window.innerHeight : window.innerHeight + 30,
      z,
      size: (2 + Math.random() * 4.5) * z,
      vy: (6 + Math.random() * 16) * z,
      vx: (Math.random() - 0.5) * 6,
      rot: Math.random() * Math.PI,
      vr: (Math.random() - 0.5) * 0.8,
      color: colors[Math.floor(Math.random() * colors.length)],
      phase: Math.random() * Math.PI * 2,
    };
  }

  setLevel(level) {
    this.level = level;
    document.body.classList.toggle('effects-off', level === 'off');
    document.body.classList.toggle('effects-reduced', level === 'reduced');
    this.resize();
    this.kick();
  }

  setPaused(paused) {
    this.paused = paused;
    document.body.classList.toggle('paused', paused);
    this.kick();
  }

  kick() {
    if (!this.running && this.active()) {
      this.last = 0;
      requestAnimationFrame(this.frame);
    }
  }

  active() {
    return !this.paused && !document.hidden && this.level !== 'off';
  }

  frame(now) {
    if (!this.active()) {
      this.running = false;
      return;
    }
    this.running = true;
    const fps = this.level === 'full' ? 60 : 30;
    if (this.last && now - this.last < 1000 / fps - 2) {
      requestAnimationFrame(this.frame);
      return;
    }
    const dt = this.last ? Math.min(0.05, (now - this.last) / 1000) : 0.016;
    this.last = now;
    this.mouse.x += (this.mouse.tx - this.mouse.x) * 0.04;
    this.mouse.y += (this.mouse.ty - this.mouse.y) * 0.04;
    const time = (now - this.start) / 1000;
    this.drawAurora(time);
    this.drawParticles(dt, time);
    requestAnimationFrame(this.frame);
  }

  drawAurora(time) {
    const gl = this.gl;
    if (!gl) return;
    gl.uniform2f(this.u.res, this.aurora.width, this.aurora.height);
    gl.uniform1f(this.u.time, time);
    const aspect = this.aurora.width / this.aurora.height;
    gl.uniform2f(this.u.mouse, (this.mouse.x - 0.5) * aspect, 0.5 - this.mouse.y);
    gl.uniform1f(this.u.level, this.level === 'full' ? 0.9 : 0.7);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    if (!this.aurora.classList.contains('ready')) this.aurora.classList.add('ready');
  }

  drawParticles(dt, time) {
    const ctx = this.ctx;
    const w = this.particlesCanvas.width;
    const h = this.particlesCanvas.height;
    ctx.clearRect(0, 0, w, h);
    const mx = (this.mouse.x - 0.5) * 40;
    const my = (this.mouse.y - 0.5) * 30;
    for (const p of this.particles) {
      p.y -= p.vy * dt;
      p.x += (p.vx + Math.sin(time * 0.6 + p.phase) * 4) * dt;
      p.rot += p.vr * dt;
      if (p.y < -30) Object.assign(p, this.spawn());
      const x = p.x - mx * p.z;
      const y = p.y - my * p.z;
      const twinkle = 0.55 + 0.45 * Math.sin(time * 2 + p.phase);
      ctx.globalAlpha = 0.32 * twinkle * p.z;
      const glow = p.size * 7;
      ctx.drawImage(this.sprite, x - glow / 2, y - glow / 2, glow, glow);
      ctx.globalAlpha = 0.85 * twinkle * p.z;
      ctx.save();
      ctx.translate(x, y);
      ctx.rotate(p.rot);
      ctx.fillStyle = p.color;
      ctx.fillRect(-p.size / 2, -p.size / 2, p.size, p.size);
      ctx.restore();
    }
    if (this.level === 'full') this.drawStreaks(dt, w, h);
    ctx.globalAlpha = 1;
  }

  drawStreaks(dt, w, h) {
    if (Math.random() < dt * 0.12 && this.streaks.length < 2) {
      this.streaks.push({ x: Math.random() * w * 0.8, y: Math.random() * h * 0.4, life: 0, len: 120 + Math.random() * 160, speed: 700 + Math.random() * 400 });
    }
    const ctx = this.ctx;
    this.streaks = this.streaks.filter((s) => {
      s.life += dt;
      const dist = s.life * s.speed;
      const x = s.x + dist * 0.9;
      const y = s.y + dist * 0.42;
      const fade = Math.max(0, 1 - s.life / 1.1);
      const grad = ctx.createLinearGradient(x, y, x - s.len * 0.9, y - s.len * 0.42);
      grad.addColorStop(0, `rgba(240,220,255,${0.75 * fade})`);
      grad.addColorStop(1, 'rgba(240,220,255,0)');
      ctx.globalAlpha = 1;
      ctx.strokeStyle = grad;
      ctx.lineWidth = 1.4;
      ctx.beginPath();
      ctx.moveTo(x, y);
      ctx.lineTo(x - s.len * 0.9, y - s.len * 0.42);
      ctx.stroke();
      return fade > 0 && x < w + 200;
    });
  }
}
