import { useState, type ReactElement } from "react";

export function getPingColor(ms: number | null | undefined): {
  text: string;
  pill: string;
} {
  if (ms === null || ms === undefined) {
    return {
      text: "text-zinc-400",
      pill: "border-purple-500/25 bg-[#120D1E] text-zinc-400",
    };
  }
  if (ms <= 85) {
    return {
      text: "text-emerald-400",
      pill: "border-emerald-500/40 bg-emerald-500/15 text-emerald-300",
    };
  }
  if (ms <= 145) {
    return {
      text: "text-lime-400",
      pill: "border-lime-500/35 bg-lime-500/12 text-lime-300",
    };
  }
  if (ms <= 200) {
    return {
      text: "text-amber-300",
      pill: "border-amber-500/35 bg-amber-500/12 text-amber-300",
    };
  }
  if (ms <= 260) {
    return {
      text: "text-orange-400",
      pill: "border-orange-500/40 bg-orange-500/12 text-orange-300",
    };
  }
  return {
    text: "text-rose-400",
    pill: "border-rose-500/45 bg-rose-500/15 text-rose-300",
  };
}

function renderInlineFlag(code: string): ReactElement | null {
  switch (code) {
    case "US":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#B22234" />
          <path
            d="M0 3.1h28M0 6.2h28M0 9.3h28M0 12.4h28M0 15.5h28M0 18.6h28"
            stroke="#FFF"
            strokeWidth="1.5"
          />
          <rect width="12.5" height="10.8" fill="#3C3B6E" />
          <circle cx="3" cy="2.6" r="0.7" fill="#FFF" />
          <circle cx="6.2" cy="2.6" r="0.7" fill="#FFF" />
          <circle cx="9.4" cy="2.6" r="0.7" fill="#FFF" />
          <circle cx="4.6" cy="5.2" r="0.7" fill="#FFF" />
          <circle cx="7.8" cy="5.2" r="0.7" fill="#FFF" />
          <circle cx="3" cy="7.8" r="0.7" fill="#FFF" />
          <circle cx="6.2" cy="7.8" r="0.7" fill="#FFF" />
          <circle cx="9.4" cy="7.8" r="0.7" fill="#FFF" />
        </svg>
      );
    case "NL":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="6.7" y="0" fill="#AE1C28" />
          <rect width="28" height="6.7" y="6.65" fill="#FFF" />
          <rect width="28" height="6.7" y="13.3" fill="#21468B" />
        </svg>
      );
    case "MX":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="9.4" height="20" x="0" fill="#006847" />
          <rect width="9.4" height="20" x="9.3" fill="#FFF" />
          <rect width="9.4" height="20" x="18.6" fill="#CE1126" />
          <circle cx="14" cy="10" r="2.3" fill="#8C5A2B" />
        </svg>
      );
    case "RO":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="9.4" height="20" x="0" fill="#002B7F" />
          <rect width="9.4" height="20" x="9.3" fill="#FCD116" />
          <rect width="9.4" height="20" x="18.6" fill="#CE1126" />
        </svg>
      );
    case "CH":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#D52B1E" />
          <rect x="12" y="4" width="4" height="12" fill="#FFF" />
          <rect x="8" y="8" width="12" height="4" fill="#FFF" />
        </svg>
      );
    case "CA":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="7" height="20" x="0" fill="#D80621" />
          <rect width="14" height="20" x="7" fill="#FFF" />
          <rect width="7" height="20" x="21" fill="#D80621" />
          <path
            d="M14 4.5l1.1 2.7 2.4-.5-.8 2.1 1.7 1-1.9 1.1.3 1.4-2.1-.3v3h-1.4v-3l-2.1.3.3-1.4-1.9-1.1 1.7-1-.8-2.1 2.4.5z"
            fill="#D80621"
          />
        </svg>
      );
    case "JP":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#FFF" />
          <circle cx="14" cy="10" r="5" fill="#BC002D" />
        </svg>
      );
    case "PL":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="10" y="0" fill="#FFF" />
          <rect width="28" height="10" y="10" fill="#DC143C" />
        </svg>
      );
    case "NO":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#BA0C2F" />
          <rect x="7" y="0" width="5" height="20" fill="#FFF" />
          <rect x="0" y="7.5" width="28" height="5" fill="#FFF" />
          <rect x="8.2" y="0" width="2.6" height="20" fill="#00205B" />
          <rect x="0" y="8.7" width="28" height="2.6" fill="#00205B" />
        </svg>
      );
    case "SG":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="10" y="0" fill="#EF3340" />
          <rect width="28" height="10" y="10" fill="#FFF" />
          <circle cx="7" cy="5" r="3.2" fill="#FFF" />
          <circle cx="8.3" cy="5" r="2.7" fill="#EF3340" />
        </svg>
      );
    case "DE":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="6.7" y="0" fill="#000" />
          <rect width="28" height="6.7" y="6.65" fill="#DD0000" />
          <rect width="28" height="6.7" y="13.3" fill="#FFCE00" />
        </svg>
      );
    case "FR":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="9.4" height="20" x="0" fill="#0055A4" />
          <rect width="9.4" height="20" x="9.3" fill="#FFF" />
          <rect width="9.4" height="20" x="18.6" fill="#EF4135" />
        </svg>
      );
    case "CL":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="10" y="0" fill="#FFF" />
          <rect width="28" height="10" y="10" fill="#D52B1E" />
          <rect width="10" height="10" x="0" y="0" fill="#0039A6" />
          <circle cx="5" cy="5" r="2" fill="#FFF" />
        </svg>
      );
    case "AR":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="6.7" y="0" fill="#74ACDF" />
          <rect width="28" height="6.7" y="6.65" fill="#FFF" />
          <rect width="28" height="6.7" y="13.3" fill="#74ACDF" />
          <circle cx="14" cy="10" r="2" fill="#F6B40E" />
        </svg>
      );
    case "BR":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#009C3B" />
          <polygon points="14,2.5 25,10 14,17.5 3,10" fill="#FFDF00" />
          <circle cx="14" cy="10" r="3.8" fill="#002776" />
        </svg>
      );
    case "GB":
    case "UK":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#012169" />
          <path d="M0 0L28 20M28 0L0 20" stroke="#FFF" strokeWidth="3.2" />
          <path d="M0 0L28 20M28 0L0 20" stroke="#C8102E" strokeWidth="1.6" />
          <rect x="11.5" y="0" width="5" height="20" fill="#FFF" />
          <rect x="0" y="7.5" width="28" height="5" fill="#FFF" />
          <rect x="12.5" y="0" width="3" height="20" fill="#C8102E" />
          <rect x="0" y="8.5" width="28" height="3" fill="#C8102E" />
        </svg>
      );
    case "SE":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#006AA7" />
          <rect x="8" y="0" width="4" height="20" fill="#FECC00" />
          <rect x="0" y="8" width="28" height="4" fill="#FECC00" />
        </svg>
      );
    case "IT":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="9.4" height="20" x="0" fill="#009246" />
          <rect width="9.4" height="20" x="9.3" fill="#FFF" />
          <rect width="9.4" height="20" x="18.6" fill="#CE2B37" />
        </svg>
      );
    case "ES":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="5" y="0" fill="#AA151B" />
          <rect width="28" height="10" y="5" fill="#F1BF00" />
          <rect width="28" height="5" y="15" fill="#AA151B" />
        </svg>
      );
    case "CO":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="10" y="0" fill="#FCD116" />
          <rect width="28" height="5" y="10" fill="#003893" />
          <rect width="28" height="5" y="15" fill="#CE1126" />
        </svg>
      );
    case "PE":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="9.4" height="20" x="0" fill="#D91023" />
          <rect width="9.4" height="20" x="9.3" fill="#FFF" />
          <rect width="9.4" height="20" x="18.6" fill="#D91023" />
        </svg>
      );
    case "UY":
      return (
        <svg viewBox="0 0 28 20" className="h-full w-full">
          <rect width="28" height="20" fill="#FFF" />
          <path d="M0 3.5h28M0 8h28M0 12.5h28M0 17h28" stroke="#0038A8" strokeWidth="2.2" />
          <rect width="10" height="10" fill="#FFF" />
          <circle cx="5" cy="5" r="2.6" fill="#FCD116" />
        </svg>
      );
    default:
      return null;
  }
}

export function CountryFlag({
  country,
  className = "h-5 w-7",
}: {
  country: string | null | undefined;
  className?: string;
}) {
  const [imgFailed, setImgFailed] = useState(false);
  const code = (country ?? "").trim().toUpperCase();

  if (!code || code === "—") {
    return (
      <span
        className={`inline-flex shrink-0 items-center justify-center rounded border border-purple-500/25 bg-[#120D1E] text-[10px] font-bold text-zinc-400 ${className}`}
      >
        —
      </span>
    );
  }

  const inline = renderInlineFlag(code);
  if (inline) {
    return (
      <span
        title={code}
        className={`inline-flex shrink-0 overflow-hidden rounded border border-white/15 shadow-sm ${className}`}
      >
        {inline}
      </span>
    );
  }

  const isoLower = (code === "UK" ? "gb" : code).toLowerCase();
  if (!imgFailed && /^[a-z]{2}$/.test(isoLower)) {
    return (
      <span
        title={code}
        className={`inline-flex shrink-0 overflow-hidden rounded border border-white/15 bg-[#120D1E] shadow-sm ${className}`}
      >
        <img
          src={`https://flagcdn.com/w40/${isoLower}.png`}
          alt={code}
          className="h-full w-full object-cover"
          onError={() => setImgFailed(true)}
        />
      </span>
    );
  }

  return (
    <span
      className={`inline-flex shrink-0 items-center justify-center rounded border border-purple-500/25 bg-[#120D1E] text-[10px] font-bold text-purple-200 ${className}`}
    >
      {code}
    </span>
  );
}
