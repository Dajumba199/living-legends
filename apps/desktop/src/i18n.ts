export type Lang = "en" | "id";

type Entry = { en: string; id: string };

const strings = {
  // chrome
  saveHall: { en: "Save Hall", id: "Aula Arsip" },
  seed: { en: "Seed {seed}", id: "Benih {seed}" },
  language: { en: "Language", id: "Bahasa" },

  // save hall
  hallSubtitle: {
    en: "Shape a mortal life from first steps to final legacy. Every choice is recorded in your local chronicle and preserved with deterministic precision.",
    id: "Bentuk satu hidup fana dari langkah pertama sampai warisan terakhir. Setiap pilihan tercatat di chronicle lokal Anda dan dijaga dengan presisi deterministik.",
  },
  newLife: { en: "Begin a New Life", id: "Mulai Hidup Baru" },
  backup: { en: "Backup Database", id: "Cadangkan Basis Data" },
  footnoteStorage: { en: "Local SQLite Storage (WAL)", id: "Penyimpanan SQLite Lokal (WAL)" },
  footnoteEngine: { en: "Deterministic SplitMix64 Engine", id: "Mesin SplitMix64 Deterministik" },
  chronicleSlots: { en: "Chronicle Slots", id: "Slot Chronicle" },
  savedCount: { en: "{count} saved", id: "{count} tersimpan" },
  noChronicles: { en: "No Chronicles Recorded", id: "Belum Ada Chronicle" },
  noChroniclesHint: {
    en: "Begin a new life to start your first legend.",
    id: "Mulai hidup baru untuk menulis legenda pertama Anda.",
  },
  living: { en: "Living", id: "Hidup" },
  completed: { en: "Completed", id: "Tamat" },
  age: { en: "Age {age}", id: "Umur {age}" },
  hp: { en: "{hp} HP", id: "{hp} HP" },
  gold: { en: "{gold} Gold", id: "{gold} Emas" },
  lastPlayed: { en: "Last played {when}", id: "Terakhir dimainkan {when}" },
  continueLife: { en: "Continue", id: "Lanjutkan" },
  readChronicle: { en: "Read Chronicle", id: "Baca Chronicle" },
  deleteSave: { en: "Delete {name}", id: "Hapus {name}" },
  eraseTitle: { en: "Erase Chronicle?", id: "Hapus Chronicle?" },
  eraseBody: {
    en: "This will permanently delete {name} and its entire life history from local storage.",
    id: "{name} dan seluruh riwayat hidupnya akan dihapus permanen dari penyimpanan lokal.",
  },
  cancel: { en: "Cancel", id: "Batal" },
  deleteForever: { en: "Delete Permanently", id: "Hapus Permanen" },
  chronicleDeleted: { en: "Chronicle deleted.", id: "Chronicle dihapus." },
  backupWritten: { en: "Backup written to {path}", id: "Cadangan ditulis ke {path}" },

  // dossier
  vitality: { en: "Vitality", id: "Vitalitas" },
  treasury: { en: "Treasury", id: "Kas" },
  traits: { en: "Traits", id: "Sifat" },
  skills: { en: "Skills", id: "Keterampilan" },
  noTraits: { en: "No defining traits yet.", id: "Belum ada sifat yang menonjol." },
  noSkills: { en: "No trained skills yet.", id: "Belum ada keterampilan terlatih." },
  stageChildhood: { en: "Childhood", id: "Masa Kecil" },
  stageYouth: { en: "Youth", id: "Muda" },
  stageAdulthood: { en: "Adulthood", id: "Dewasa" },
  stageElder: { en: "Elder", id: "Sepuh" },
  dossierSub: { en: "{species} · Age {age} ({stage})", id: "{species} · Umur {age} ({stage})" },
  year: { en: "Year {year}", id: "Tahun {year}" },

  // stage
  stageYearLine: { en: "Year {year} · Age {age}", id: "Tahun {year} · Umur {age}" },
  stageCalendar: { en: "Month {month}, Day {day}", id: "Bulan {month}, Hari {day}" },
  storyAwaits: { en: "Your Story Awaits", id: "Kisah Anda Menanti" },
  yearPasses: { en: "Year {year} Passes", id: "Tahun {year} Berlalu" },
  storyAwaitsProse: {
    en: "Step forward into your first year. Each passing year brings new trials, trades, and turning points.",
    id: "Melangkahlah ke tahun pertama Anda. Setiap tahun membawa ujian, pekerjaan, dan persimpangan baru.",
  },
  yearPassesProse: {
    en: "No fateful crossroads remain unresolved. Advance another year to see what fortune brings.",
    id: "Tidak ada persimpangan yang belum diputuskan. Majukan satu tahun untuk melihat apa yang dibawa nasib.",
  },
  ageOneYear: { en: "Age One Year", id: "Tambah Satu Tahun" },
  advancing: { en: "Advancing...", id: "Memajukan..." },
  professionDelta: { en: "Profession: {name}", id: "Profesi: {name}" },
  cost: { en: "-{cost} Gold", id: "-{cost} Emas" },
  requires: { en: "Requires {cost} Gold", id: "Butuh {cost} Emas" },
  hintChoose: { en: "Press 1-3 to choose an option", id: "Tekan 1-3 untuk memilih" },
  hintAdvance: { en: "Press Enter or Space to age one year", id: "Tekan Enter atau Spasi untuk tambah satu tahun" },
  autosaved: { en: "Autosaved after every turn", id: "Tersimpan otomatis tiap giliran" },

  // chronicle
  chronicle: { en: "Chronicle", id: "Chronicle" },
  entries: { en: "{count} entries", id: "{count} catatan" },
  chronicleEmpty: {
    en: "Your chronicle is blank. Events and choices will be inscribed here as the years unfold.",
    id: "Chronicle Anda masih kosong. Peristiwa dan pilihan akan ditulis di sini seiring tahun berjalan.",
  },

  // memorial
  livedYears: { en: "{species} · Lived {years} years", id: "{species} · Hidup {years} tahun" },
  finalWealth: { en: "Final Wealth", id: "Harta Akhir" },
  profession: { en: "Profession", id: "Profesi" },
  traitsEarned: { en: "Traits Earned", id: "Sifat Diperoleh" },
  chronicleEntries: { en: "Chronicle Entries", id: "Catatan Chronicle" },
  definingTraits: { en: "Defining Traits", id: "Sifat Menentukan" },
  masteredSkills: { en: "Mastered Skills", id: "Keterampilan Dikuasai" },
  fullChronicle: { en: "Full Life Chronicle", id: "Chronicle Hidup Lengkap" },
  returnToHall: { en: "Return to Save Hall", id: "Kembali ke Aula Arsip" },
  none: { en: "None", id: "Tidak ada" },

  // new life modal
  nameLabel: { en: "Character Name", id: "Nama Karakter" },
  namePlaceholder: { en: "e.g. Alaric", id: "mis. Alaric" },
  random: { en: "Random", id: "Acak" },
  species: { en: "Species", id: "Bangsa" },
  usePresets: { en: "Use Presets", id: "Pakai Pilihan" },
  customSpecies: { en: "Custom Species", id: "Bangsa Sendiri" },
  customSpeciesPlaceholder: { en: "e.g. Dragonborn", id: "mis. Dragonborn" },
  specifySeed: { en: "Specify World Seed (Optional)", id: "Tentukan Benih Dunia (Opsional)" },
  hideSeed: { en: "Hide World Seed", id: "Sembunyikan Benih Dunia" },
  seedPlaceholder: { en: "Leave blank for random seed", id: "Kosongkan untuk benih acak" },
  errName: { en: "Please enter a character name.", id: "Isi dulu nama karakter." },
  errSpecies: { en: "Please choose or enter a species.", id: "Pilih atau tulis bangsa karakternya." },
  errSeed: { en: "World seed must be a non-negative integer.", id: "Benih dunia harus bilangan bulat non-negatif." },
  startChronicle: { en: "Start Chronicle", id: "Mulai Chronicle" },
  creating: { en: "Creating...", id: "Membuat..." },

  // species labels stay proper nouns, only Human is translated
  speciesHuman: { en: "Human", id: "Manusia" },

  // market
  market: { en: "Market", id: "Pasar" },
  inventory: { en: "Belongings", id: "Bekal" },
  goToMarket: { en: "Go to the market", id: "Pergi ke pasar" },
  marketHint: {
    en: "Gold buys gear that opens roads a bare purse cannot.",
    id: "Emas membeli bekal yang membuka jalan yang tak terjangkau kantong kosong.",
  },
  buy: { en: "Buy", id: "Beli" },
  ownedLabel: { en: "Owned", id: "Dimiliki" },
  needsAge: { en: "Age {age}+", id: "Umur {age}+" },
  close: { en: "Close", id: "Tutup" },
  purchaseDone: { en: "Bought {name}.", id: "{name} dibeli." },
  marketGold: { en: "{gold} Gold to spend", id: "{gold} Emas untuk dibelanjakan" },
  errNotEnoughGold: { en: "Not enough gold.", id: "Emas tidak cukup." },
  errTooYoung: { en: "Too young to buy that.", id: "Umur belum cukup untuk itu." },
  errAlreadyOwned: { en: "You already own that.", id: "Itu sudah Anda miliki." },
  errDead: { en: "This life has ended.", id: "Hidup ini sudah berakhir." },
  errUnknownItem: { en: "That item is not for sale.", id: "Barang itu tidak dijual." },
  errGeneric: { en: "The merchant refuses.", id: "Pedagang menolak." },
  // family and succession
  family: { en: "Family", id: "Keluarga" },
  spouseLabel: { en: "Spouse", id: "Pasangan" },
  childrenLabel: { en: "Children", id: "Anak" },
  childLine: { en: "{name}, {age}", id: "{name}, {age} th" },
  successionTitle: { en: "The line can continue", id: "Garis keturunan bisa berlanjut" },
  successionHint: {
    en: "This life has ended. An heir may take up the family name.",
    id: "Hidup ini berakhir. Seorang ahli waris bisa melanjutkan nama keluarga.",
  },
  continueAs: { en: "Continue as {name}", id: "Lanjutkan sebagai {name}" },
  noHeir: { en: "No heir to carry the name.", id: "Tidak ada ahli waris." },
  successionFailed: { en: "No heir could take up the name.", id: "Tidak ada ahli waris yang bisa melanjutkan." },
} satisfies Record<string, Entry>;

/** Market goods: canonical id → name and effect line per language. */
const ITEM_TEXT: Record<string, Entry & { descEn: string; descId: string }> = {
  herb_bundle: {
    en: "Herb Bundle",
    id: "Rampa Herbal",
    descEn: "+8 vitality, can be bought again",
    descId: "+8 vitalitas, boleh dibeli lagi",
  },
  warm_cloak: {
    en: "Warm Cloak",
    id: "Mantel Tebal",
    descEn: "+5 vitality",
    descId: "+5 vitalitas",
  },
  hand_tools: {
    en: "Hand Tools",
    id: "Perkakas Tangan",
    descEn: "+2 craft",
    descId: "+2 kerajinan",
  },
  old_book: {
    en: "Old Book",
    id: "Buku Tua",
    descEn: "+3 knowledge",
    descId: "+3 pengetahuan",
  },
  short_sword: {
    en: "Short Sword",
    id: "Pedang Pendek",
    descEn: "+3 combat, opens the bandit road",
    descId: "+3 tempur, membuka jalan bandit",
  },
  horse: {
    en: "Horse",
    id: "Kuda",
    descEn: "+3 mobility, opens the northern road",
    descId: "+3 mobilitas, membuka jalan utara",
  },
  cart: {
    en: "Trade Cart",
    id: "Kereta Barang",
    descEn: "+2 craft, +1 charm",
    descId: "+2 kerajinan, +1 karisma",
  },
  small_house: {
    en: "Small House",
    id: "Rumah Kecil",
    descEn: "+10 vitality, you own land",
    descId: "+10 vitalitas, Anda punya tanah",
  },
};

export const itemName = (id: string): string => {
  const row = ITEM_TEXT[id];
  if (!row) return id;
  return current === "id" ? row.id : row.en;
};

export const itemDesc = (id: string): string => {
  const row = ITEM_TEXT[id];
  if (!row) return "";
  return current === "id" ? row.descId : row.descEn;
};

export type StringKey = keyof typeof strings;

const STORAGE_KEY = "living-legends.lang";

let current: Lang = (() => {
  const stored = typeof localStorage !== "undefined" ? localStorage.getItem(STORAGE_KEY) : null;
  return stored === "id" || stored === "en" ? stored : "en";
})();

export const getLang = (): Lang => current;

export const setLang = (lang: Lang): void => {
  current = lang;
  try {
    localStorage.setItem(STORAGE_KEY, lang);
  } catch {
    /* storage unavailable: language is per-session */
  }
};

export const t = (key: StringKey, vars?: Record<string, string | number>): string => {
  let text: string = strings[key][current];
  if (vars) {
    for (const [name, value] of Object.entries(vars)) {
      text = text.split(`{${name}}`).join(String(value));
    }
  }
  return text;
};

/** Species names are proper nouns in English; Indonesian keeps a preset translation. */
const SPECIES_ID: Record<string, string> = {
  human: "Manusia",
  dwarf: "Kurcaci",
  halfling: "Orang Kecil",
  elf: "Elf",
};

export const speciesLabel = (species: string): string =>
  current === "id" ? (SPECIES_ID[species.toLowerCase()] ?? species) : species;

/** Profession names come from game content, so they are mapped, not translated inline. */
const PROFESSION_ID: Record<string, string> = {
  apprentice: "Magang",
  merchant: "Pedagang",
  laborer: "Buruh",
  soldier: "Prajurit",
  knight: "Ksatria",
};

export const professionLabel = (profession: string): string =>
  current === "id" ? (PROFESSION_ID[profession.toLowerCase()] ?? profession) : profession;
