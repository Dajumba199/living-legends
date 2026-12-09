import React from "react";
import type { Appearance } from "../types/game";

export const SKIN_SWATCHES = [
  { label: "Porcelain", hex: "#f4d7c4", shade: "#d9b098" },
  { label: "Warm Ivory", hex: "#e5bc9c", shade: "#c69674" },
  { label: "Golden Olive", hex: "#cfa078", shade: "#ae7e56" },
  { label: "Bronze", hex: "#a9744f", shade: "#865738" },
  { label: "Umber", hex: "#7d4f36", shade: "#5e3824" },
  { label: "Obsidian", hex: "#543628", shade: "#3b241a" },
] as const;

export const HAIR_SWATCHES = [
  { label: "Raven", hex: "#1f1c1d" },
  { label: "Chestnut", hex: "#5a3524" },
  { label: "Auburn", hex: "#8e3e28" },
  { label: "Honey Gold", hex: "#c99b49" },
  { label: "Ash Blonde", hex: "#d8c7a3" },
  { label: "Silver", hex: "#c7ccd4" },
  { label: "Crimson", hex: "#7e252e" },
  { label: "Emerald", hex: "#2f5d4b" },
] as const;

export const EYE_SWATCHES = [
  { label: "Amber", hex: "#b88234" },
  { label: "Sapphire", hex: "#3d6b99" },
  { label: "Emerald", hex: "#3e7a57" },
  { label: "Slate", hex: "#6a737d" },
  { label: "Violet", hex: "#765496" },
  { label: "Obsidian", hex: "#262120" },
] as const;

export const HAIR_STYLE_LABELS = [
  "Shaved",
  "Short Crop",
  "Swept Locks",
  "Long Flowing",
  "Braided Crown",
  "Noble Bob",
  "Wild Mane",
  "Scholar Part",
] as const;

export const EYE_STYLE_LABELS = [
  "Calm",
  "Sharp",
  "Noble",
  "Weary",
  "Mystic",
] as const;

export const FACIAL_HAIR_LABELS = [
  "Clean",
  "Stubble",
  "Short Beard",
  "Braided Beard",
  "Mustache",
] as const;

export const ACCESSORY_LABELS = [
  "None",
  "Gold Circlet",
  "Battle Scar",
  "Spectacles",
  "Cloak Hood",
  "Gold Earrings",
] as const;

export function randomAppearance(species: string): Appearance {
  const sp = species.trim().toLowerCase();
  const r = (max: number) => Math.floor(Math.random() * (max + 1));
  return {
    skin_tone: sp === "elf" ? r(2) : r(5),
    hair_style: r(7),
    hair_color: sp === "elf" ? [3, 4, 5, 0][r(3)] : r(7),
    eye_style: r(4),
    eye_color: r(5),
    facial_hair: sp === "dwarf" ? 2 + r(2) : sp === "elf" ? 0 : r(4),
    accessory: r(5),
  };
}

interface CharacterPortraitProps {
  appearance: Appearance;
  species: string;
  ageYears?: number;
  isAlive?: boolean;
  size?: number;
  className?: string;
}

export const CharacterPortrait: React.FC<CharacterPortraitProps> = ({
  appearance,
  species,
  ageYears = 20,
  isAlive = true,
  size = 64,
  className,
}) => {
  const skin = SKIN_SWATCHES[appearance.skin_tone % SKIN_SWATCHES.length];
  const baseHair = HAIR_SWATCHES[appearance.hair_color % HAIR_SWATCHES.length].hex;
  const hair = ageYears >= 65 ? "#c9cdd4" : baseHair;
  const eye = EYE_SWATCHES[appearance.eye_color % EYE_SWATCHES.length].hex;

  const sp = species.trim().toLowerCase();
  const isElf = sp === "elf";
  const isDwarf = sp === "dwarf";
  const showFacialHair = ageYears >= 14 && appearance.facial_hair > 0;
  const showHood = appearance.accessory === 4;

  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 120 120"
      className={className}
      style={{
        borderRadius: "12px",
        filter: isAlive ? "none" : "grayscale(0.75) brightness(0.78)",
        flexShrink: 0,
      }}
      aria-label={`${species} character portrait`}
    >
      {/* Background Medallion */}
      <defs>
        <radialGradient id="portraitBg" cx="50%" cy="35%" r="70%">
          <stop offset="0%" stopColor="#2e271f" />
          <stop offset="100%" stopColor="#14110e" />
        </radialGradient>
      </defs>
      <rect x="0" y="0" width="120" height="120" rx="14" fill="url(#portraitBg)" />
      <rect
        x="1.5"
        y="1.5"
        width="117"
        height="117"
        rx="13"
        fill="none"
        stroke="rgba(212, 168, 83, 0.42)"
        strokeWidth="1.5"
      />

      {/* Cloak Hood (back layer) */}
      {showHood && (
        <path
          d="M22 118 C22 65, 32 18, 60 18 C88 18, 98 65, 98 118 Z"
          fill="#26201a"
          stroke="#463a2e"
          strokeWidth="1.5"
        />
      )}

      {/* Long Hair Back Layer */}
      {appearance.hair_style === 3 && (
        <path d="M31 46 C26 70, 27 98, 34 114 L86 114 C93 98, 94 70, 89 46 Z" fill={hair} />
      )}
      {appearance.hair_style === 6 && (
        <path
          d="M26 42 C20 62, 23 86, 30 98 L90 98 C97 86, 100 62, 94 42 Z"
          fill={hair}
        />
      )}

      {/* Shoulders / Tunic */}
      <path
        d="M20 120 C24 94, 40 88, 60 88 C80 88, 96 94, 100 120 Z"
        fill={isElf ? "#2a3f34" : isDwarf ? "#4c2c24" : "#342d26"}
        stroke="rgba(218, 196, 158, 0.22)"
        strokeWidth="1.2"
      />
      <path d="M48 88 L60 100 L72 88" fill="none" stroke="#d4a853" strokeWidth="1.5" opacity="0.65" />

      {/* Neck */}
      <rect x="50" y="74" width="20" height="18" rx="6" fill={skin.shade} />

      {/* Ears */}
      {isElf ? (
        <>
          <path d="M34 52 L19 42 L33 61 Z" fill={skin.shade} />
          <path d="M86 52 L101 42 L87 61 Z" fill={skin.shade} />
        </>
      ) : (
        <>
          <ellipse cx="33" cy="56" rx="4.5" ry="7" fill={skin.shade} />
          <ellipse cx="87" cy="56" rx="4.5" ry="7" fill={skin.shade} />
        </>
      )}

      {/* Gold Earrings */}
      {appearance.accessory === 5 && (
        <>
          <circle cx="32" cy="64" r="2.6" fill="none" stroke="#d4a853" strokeWidth="1.8" />
          <circle cx="88" cy="64" r="2.6" fill="none" stroke="#d4a853" strokeWidth="1.8" />
        </>
      )}

      {/* Head */}
      <path
        d={
          isDwarf
            ? "M35 48 C35 28, 85 28, 85 48 L84 68 C84 80, 72 86, 60 86 C48 86, 36 80, 36 68 Z"
            : "M36 48 C36 28, 84 28, 84 48 L82 66 C80 78, 70 85, 60 85 C50 85, 40 78, 38 66 Z"
        }
        fill={skin.hex}
      />

      {/* Battle Scar */}
      {appearance.accessory === 2 && (
        <path
          d="M44 42 L53 66"
          stroke="#9e4343"
          strokeWidth="2"
          strokeLinecap="round"
          opacity="0.85"
        />
      )}

      {/* Age lines */}
      {ageYears >= 55 && (
        <g stroke={skin.shade} strokeWidth="1" opacity="0.7" fill="none">
          <path d="M44 43 Q60 40 76 43" />
          <path d="M46 66 Q49 70 48 73" />
          <path d="M74 66 Q71 70 72 73" />
        </g>
      )}

      {/* Eyes & Brows */}
      <g>
        {/* Eyebrows */}
        <path
          d={
            appearance.eye_style === 1
              ? "M42 47 L54 49"
              : appearance.eye_style === 3
                ? "M42 49 L54 47"
                : "M42 48 Q48 45 54 48"
          }
          stroke={hair}
          strokeWidth="2.3"
          strokeLinecap="round"
          fill="none"
        />
        <path
          d={
            appearance.eye_style === 1
              ? "M78 47 L66 49"
              : appearance.eye_style === 3
                ? "M78 49 L66 47"
                : "M66 48 Q72 45 78 48"
          }
          stroke={hair}
          strokeWidth="2.3"
          strokeLinecap="round"
          fill="none"
        />

        {/* Sclera + Iris */}
        <ellipse cx="48" cy="54" rx="4.5" ry={appearance.eye_style === 2 ? 3.5 : 2.9} fill="#f7f2ea" />
        <ellipse cx="72" cy="54" rx="4.5" ry={appearance.eye_style === 2 ? 3.5 : 2.9} fill="#f7f2ea" />
        <circle cx="48" cy="54" r="2.3" fill={eye} />
        <circle cx="72" cy="54" r="2.3" fill={eye} />
        <circle cx="48" cy="54" r="1.1" fill="#14110e" />
        <circle cx="72" cy="54" r="1.1" fill="#14110e" />
        {appearance.eye_style === 4 && (
          <>
            <circle cx="48" cy="54" r="4.5" fill="none" stroke="#d4a853" strokeWidth="0.9" opacity="0.65" />
            <circle cx="72" cy="54" r="4.5" fill="none" stroke="#d4a853" strokeWidth="0.9" opacity="0.65" />
          </>
        )}
      </g>

      {/* Nose & Mouth */}
      <path d="M60 55 L58 64 L62 64" fill="none" stroke={skin.shade} strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
      <path
        d={ageYears < 12 ? "M54 71 Q60 75 66 71" : "M54 72 Q60 73.5 66 72"}
        fill="none"
        stroke="#7a493c"
        strokeWidth="1.8"
        strokeLinecap="round"
      />

      {/* Facial Hair */}
      {showFacialHair && appearance.facial_hair === 1 && (
        <path
          d="M42 68 Q60 85 78 68 L76 76 Q60 86 44 76 Z"
          fill={hair}
          opacity="0.35"
        />
      )}
      {showFacialHair && appearance.facial_hair === 2 && (
        <path
          d="M39 64 C40 82, 50 88, 60 88 C70 88, 80 82, 81 64 C74 72, 68 74, 60 74 C52 74, 46 72, 39 64 Z"
          fill={hair}
        />
      )}
      {showFacialHair && appearance.facial_hair === 3 && (
        <path
          d="M38 63 C38 82, 48 92, 55 104 L60 100 L65 104 C72 92, 82 82, 82 63 C74 72, 68 74, 60 74 C52 74, 46 72, 38 63 Z"
          fill={hair}
        />
      )}
      {showFacialHair && appearance.facial_hair === 4 && (
        <path
          d="M47 69 Q54 66 60 69 Q66 66 73 69 Q66 72 60 70 Q54 72 47 69 Z"
          fill={hair}
        />
      )}

      {/* Spectacles */}
      {appearance.accessory === 3 && (
        <g stroke="#d4a853" strokeWidth="1.5" fill="rgba(212, 168, 83, 0.08)">
          <circle cx="48" cy="54" r="6.8" />
          <circle cx="72" cy="54" r="6.8" />
          <line x1="54.8" y1="54" x2="65.2" y2="54" />
        </g>
      )}

      {/* Hair Styles (front/top) */}
      {appearance.hair_style === 1 && (
        <path d="M36 45 C36 27, 84 27, 84 45 C75 37, 45 37, 36 45 Z" fill={hair} />
      )}
      {appearance.hair_style === 2 && (
        <path d="M34 48 C34 25, 86 24, 86 46 C77 35, 58 34, 42 43 Z" fill={hair} />
      )}
      {appearance.hair_style === 3 && (
        <path d="M33 48 C34 24, 86 24, 87 48 C78 36, 42 36, 33 48 Z" fill={hair} />
      )}
      {appearance.hair_style === 4 && (
        <g fill={hair}>
          <path d="M35 46 C35 25, 85 25, 85 46 C76 36, 44 36, 35 46 Z" />
          <rect x="37" y="29" width="46" height="6" rx="3" stroke="rgba(0,0,0,0.25)" strokeWidth="1" />
        </g>
      )}
      {appearance.hair_style === 5 && (
        <path d="M33 48 C33 25, 87 25, 87 48 L88 67 L81 62 L80 42 C68 38, 52 38, 40 42 L39 62 L32 67 Z" fill={hair} />
      )}
      {appearance.hair_style === 6 && (
        <path d="M31 48 C32 21, 88 21, 89 48 C79 34, 65 32, 60 39 C55 32, 41 34, 31 48 Z" fill={hair} />
      )}
      {appearance.hair_style === 7 && (
        <path d="M35 47 C35 26, 85 26, 85 47 C74 39, 64 38, 58 34 C50 40, 42 41, 35 47 Z" fill={hair} />
      )}

      {/* Gold Circlet */}
      {appearance.accessory === 1 && (
        <g>
          <path
            d="M36 39 Q60 34 84 39"
            fill="none"
            stroke="#e4be72"
            strokeWidth="2.6"
            strokeLinecap="round"
          />
          <polygon points="60,31 63,36 60,41 57,36" fill="#d4a853" stroke="#17120c" strokeWidth="0.8" />
        </g>
      )}
    </svg>
  );
};
