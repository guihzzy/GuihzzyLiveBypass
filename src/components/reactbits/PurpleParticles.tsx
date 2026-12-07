import { useEffect, useRef } from "react";

interface PurpleParticlesProps {
  active: boolean;
  animate?: boolean;
}

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  radius: number;
  alpha: number;
}

export function PurpleParticles({
  active,
  animate = true,
}: PurpleParticlesProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const activeRef = useRef(active);
  activeRef.current = active;

  useEffect(() => {
    if (!animate) return;
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    let animId = 0;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);

    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      canvas.width = Math.max(1, Math.floor(rect.width * dpr));
      canvas.height = Math.max(1, Math.floor(rect.height * dpr));
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    };

    resize();
    window.addEventListener("resize", resize);

    const count = 34;
    const particles: Particle[] = Array.from({ length: count }, () => ({
      x: Math.random() * window.innerWidth,
      y: Math.random() * window.innerHeight,
      vx: (Math.random() - 0.5) * 0.22,
      vy: (Math.random() - 0.5) * 0.22,
      radius: Math.random() * 1.4 + 0.5,
      alpha: Math.random() * 0.35 + 0.12,
    }));

    const draw = () => {
      const w = canvas.clientWidth;
      const h = canvas.clientHeight;
      ctx.clearRect(0, 0, w, h);

      const isActive = activeRef.current;
      const speedMul = isActive ? 1.55 : 1.0;

      for (let i = 0; i < particles.length; i++) {
        const p = particles[i];
        p.x += p.vx * speedMul;
        p.y += p.vy * speedMul;

        if (p.x < 0) p.x = w;
        if (p.x > w) p.x = 0;
        if (p.y < 0) p.y = h;
        if (p.y > h) p.y = 0;

        ctx.beginPath();
        ctx.arc(p.x, p.y, p.radius, 0, Math.PI * 2);
        ctx.fillStyle = isActive
          ? `rgba(192, 132, 252, ${Math.min(1, p.alpha + 0.22)})`
          : `rgba(147, 51, 234, ${p.alpha})`;
        ctx.fill();
      }

      animId = requestAnimationFrame(draw);
    };

    animId = requestAnimationFrame(draw);

    return () => {
      cancelAnimationFrame(animId);
      window.removeEventListener("resize", resize);
    };
  }, [animate]);

  return (
    <div className="pointer-events-none fixed inset-0 z-0 overflow-hidden bg-[#050409]">
      {/* Top-left & bottom-right silky purple aurora waves */}
      <svg
        viewBox="0 0 1200 760"
        preserveAspectRatio="none"
        className="absolute inset-0 h-full w-full opacity-90"
      >
        <defs>
          <radialGradient id="auraTop" cx="24%" cy="12%" r="48%">
            <stop offset="0%" stopColor="#7C3AED" stopOpacity="0.42" />
            <stop offset="45%" stopColor="#4C1D95" stopOpacity="0.16" />
            <stop offset="100%" stopColor="#050409" stopOpacity="0" />
          </radialGradient>
          <radialGradient id="auraBottom" cx="84%" cy="88%" r="46%">
            <stop
              offset="0%"
              stopColor={active ? "#A855F7" : "#7E22CE"}
              stopOpacity={active ? "0.46" : "0.34"}
            />
            <stop offset="50%" stopColor="#3B0764" stopOpacity="0.14" />
            <stop offset="100%" stopColor="#050409" stopOpacity="0" />
          </radialGradient>
          <linearGradient id="ribbon" x1="0%" y1="0%" x2="100%" y2="100%">
            <stop offset="0%" stopColor="#A855F7" stopOpacity="0.32" />
            <stop offset="55%" stopColor="#6D28D9" stopOpacity="0.1" />
            <stop offset="100%" stopColor="#050409" stopOpacity="0" />
          </linearGradient>
        </defs>

        <rect width="1200" height="760" fill="url(#auraTop)" />
        <rect width="1200" height="760" fill="url(#auraBottom)" />

        {/* Sweeping translucent ribbon curves */}
        <path
          d="M 140 -40 C 260 120, 460 110, 620 -20 L 420 -40 Z"
          fill="url(#ribbon)"
        />
        <path
          d="M 520 790 C 740 620, 960 720, 1220 490 L 1220 790 Z"
          fill="url(#ribbon)"
        />
        <path
          d="M 160 780 C 380 650, 560 730, 810 610 C 980 530, 1080 620, 1210 540"
          fill="none"
          stroke="rgba(168, 85, 247, 0.2)"
          strokeWidth="1.5"
        />
      </svg>

      {/* Center subtle purple glow behind orb */}
      <div
        className={`absolute left-[34%] top-[44%] h-[340px] w-[340px] -translate-x-1/2 -translate-y-1/2 rounded-full blur-[115px] transition-all duration-700 ${
          active ? "bg-purple-500/30" : "bg-purple-700/20"
        }`}
      />

      {animate && <canvas ref={canvasRef} className="relative h-full w-full" />}
    </div>
  );
}
