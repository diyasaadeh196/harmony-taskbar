//! Harmony Islamic Center — Verified Athkar Library & Daily Tracker.
//!
//! Independently authored for Harmony Taskbar. Contains exclusively authentic, verified
//! Quranic verses and prophetic supplications from Sahih al-Bukhari, Sahih Muslim,
//! Sunan Abi Dawud, and Hisn al-Muslim, organized across all six daily categories.

use crate::date::Date;
use crate::i18n::tr_h;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// The six required Athkar categories.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AthkarCategory {
    #[default]
    Morning,
    Evening,
    AfterPrayer,
    BeforeSleeping,
    UponWaking,
    DailyGeneral,
}

impl AthkarCategory {
    pub const ALL: [AthkarCategory; 6] =
        [AthkarCategory::Morning, AthkarCategory::Evening, AthkarCategory::AfterPrayer, AthkarCategory::BeforeSleeping, AthkarCategory::UponWaking, AthkarCategory::DailyGeneral];

    pub fn label(self) -> &'static str {
        match self {
            Self::Morning => tr_h("Morning", "الصباح"),
            Self::Evening => tr_h("Evening", "المساء"),
            Self::AfterPrayer => tr_h("After Prayer", "بعد الصلاة"),
            Self::BeforeSleeping => tr_h("Sleep", "النوم"),
            Self::UponWaking => tr_h("Waking", "الاستيقاظ"),
            Self::DailyGeneral => tr_h("Daily", "أذكار يومية"),
        }
    }

    pub fn full_label(self) -> &'static str {
        match self {
            Self::Morning => tr_h("Morning Athkar", "أذكار الصباح"),
            Self::Evening => tr_h("Evening Athkar", "أذكار المساء"),
            Self::AfterPrayer => tr_h("After-Prayer Athkar", "أذكار بعد الصلاة"),
            Self::BeforeSleeping => tr_h("Before Sleeping", "أذكار النوم"),
            Self::UponWaking => tr_h("Upon Waking", "أذكار الاستيقاظ"),
            Self::DailyGeneral => tr_h("Daily General Athkar", "أذكار عامة يومية"),
        }
    }
}

/// A single verified Thikr entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Thikr {
    pub id: &'static str,
    pub category: AthkarCategory,
    pub arabic: &'static str,
    pub transliteration: &'static str,
    pub translation: &'static str,
    pub reference_en: &'static str,
    pub reference_ar: &'static str,
    pub target: u16,
}

impl Thikr {
    pub fn reference(&self) -> &'static str {
        tr_h(self.reference_en, self.reference_ar)
    }
}

/// Verified authentic Athkar entries across all six categories.
pub const ATHKAR: &[Thikr] = &[
    // --- Morning Athkar ---
    Thikr {
        id: "morning_kursi",
        category: AthkarCategory::Morning,
        arabic: "اللَّهُ لَا إِلَٰهَ إِلَّا هُوَ الْحَيُّ الْقَيُّومُ ۚ لَا تَأْخُذُهُ سِنَةٌ وَلَا نَوْمٌ ۚ لَّهُ مَا فِي السَّمَاوَاتِ وَمَا فِي الْأَرْضِ ۗ مَن ذَا الَّذِي يَشْفَعُ عِندَهُ إِلَّا بِإِذْنِهِ ۚ يَعْلَمُ مَا بَيْنَ أَيْدِيهِمْ وَمَا خَلْفَهُمْ ۖ وَلَا يُحِيطُونَ بِشَيْءٍ مِّنْ عِلْمِهِ إِلَّا بِمَا شَاءَ ۚ وَسِعَ كُرْسِيُّهُ السَّمَاوَاتِ وَالْأَرْضَ ۖ وَلَا يَئُودُهُ حِفْظُهُمَا ۚ وَهُوَ الْعَلِيُّ الْعَظِيمُ",
        transliteration: "Allahu la ilaha illa Huwal-Hayyul-Qayyum. La ta'khudhuhu sinatun wa la nawm...",
        translation: "Allah — there is no deity except Him, the Ever-Living, the Sustainer of all existence. Neither drowsiness overtakes Him nor sleep. To Him belongs whatever is in the heavens and whatever is on the earth...",
        reference_en: "Quran 2:255 (Ayat al-Kursi)",
        reference_ar: "سورة البقرة: ٢٥٥ (آية الكرسي)",
        target: 1,
    },
    Thikr {
        id: "morning_asbahna",
        category: AthkarCategory::Morning,
        arabic: "أَصْبَحْنَا وَأَصْبَحَ الْمُلْكُ لِلَّهِ، وَالْحَمْدُ لِلَّهِ، لَا إِلَهَ إِلَّا اللَّهُ وَحْدَهُ لَا شَرِيكَ لَهُ، لَهُ الْمُلْكُ وَلَهُ الْحَمْدُ وَهُوَ عَلَى كُلِّ شَيْءٍ قَدِيرٌ",
        transliteration: "Asbahna wa asbahal-mulku lillah, wal-hamdu lillah, la ilaha illallahu wahdahu la sharika lah, lahul-mulku wa lahul-hamdu wa huwa 'ala kulli shay'in qadir.",
        translation: "We have reached the morning and at this very time unto Allah belongs all sovereignty, and all praise is for Allah. None has the right to be worshipped except Allah alone, without partner; to Him belongs all sovereignty and praise and He is over all things omnipotent.",
        reference_en: "Sahih Muslim 2723",
        reference_ar: "صحيح مسلم ٢٧٢٣",
        target: 1,
    },
    Thikr {
        id: "morning_sayyid_istighfar",
        category: AthkarCategory::Morning,
        arabic: "اللَّهُمَّ أَنْتَ رَبِّي لَا إِلَهَ إِلَّا أَنْتَ، خَلَقْتَنِي وَأَنَا عَبْدُكَ، وَأَنَا عَلَى عَهْدِكَ وَوَعْدِكَ مَا اسْتَطَعْتُ، أَعُوذُ بِكَ مِنْ شَرِّ مَا صَنَعْتُ، أَبُوءُ لَكَ بِنِعْمَتِكَ عَلَيَّ، وَأَبُوءُ بِذَنْبِي فَاغْفِرْ لِي فَإِنَّهُ لَا يَغْفِرُ الذُّنُوبَ إِلَّا أَنْتَ",
        transliteration: "Allahumma Anta Rabbi la ilaha illa Anta, khalaqtani wa ana 'abduka, wa ana 'ala 'ahdika wa wa'dika mastata'tu, a'udhu bika min sharri ma sana'tu, abu'u laka bini'matika 'alayya, wa abu'u bidhanbi faghfir li fa'innahu la yaghfirudh-dhunuba illa Anta.",
        translation: "O Allah, You are my Lord, none has the right to be worshipped except You. You created me and I am Your servant, and I abide to Your covenant and promise as best I can. I seek refuge in You from the evil of what I have done. I acknowledge Your favor upon me and I acknowledge my sin, so forgive me, for verily none can forgive sins except You.",
        reference_en: "Sahih al-Bukhari 6306",
        reference_ar: "صحيح البخاري ٦٣٠٦",
        target: 1,
    },
    Thikr {
        id: "morning_bismillah",
        category: AthkarCategory::Morning,
        arabic: "بِسْمِ اللَّهِ الَّذِي لَا يَضُرُّ مَعَ اسْمِهِ شَيْءٌ فِي الْأَرْضِ وَلَا فِي السَّمَاءِ وَهُوَ السَّمِيعُ الْعَلِيمُ",
        transliteration: "Bismillahil-ladhi la yadurru ma'as-mihi shay'un fil-ardi wa la fis-sama'i wa Huwas-Sami'ul-'Alim.",
        translation: "In the name of Allah, with whose name nothing is harmed on earth nor in the heavens, and He is the All-Hearing, the All-Knowing.",
        reference_en: "Sunan Abi Dawud 5088; Jami' at-Tirmidhi 3388",
        reference_ar: "سنن أبي داود ٥٠٨٨ والترمذي ٣٣٨٨",
        target: 3,
    },
    Thikr {
        id: "morning_subhanallah",
        category: AthkarCategory::Morning,
        arabic: "سُبْحَانَ اللَّهِ وَبِحَمْدِهِ",
        transliteration: "Subhanallahi wa bihamdihi.",
        translation: "Glory is to Allah and praise is to Him.",
        reference_en: "Sahih Muslim 2692",
        reference_ar: "صحيح مسلم ٢٦٩٢",
        target: 100,
    },
    // --- Evening Athkar ---
    Thikr {
        id: "evening_amsayna",
        category: AthkarCategory::Evening,
        arabic: "أَمْسَيْنَا وَأَمْسَى الْمُلْكُ لِلَّهِ، وَالْحَمْدُ لِلَّهِ، لَا إِلَهَ إِلَّا اللَّهُ وَحْدَهُ لَا شَرِيكَ لَهُ، لَهُ الْمُلْكُ وَلَهُ الْحَمْدُ وَهُوَ عَلَى كُلِّ شَيْءٍ قَدِيرٌ",
        transliteration: "Amsayna wa amsal-mulku lillah, wal-hamdu lillah, la ilaha illallahu wahdahu la sharika lah, lahul-mulku wa lahul-hamdu wa huwa 'ala kulli shay'in qadir.",
        translation: "We have reached the evening and at this very time unto Allah belongs all sovereignty, and all praise is for Allah. None has the right to be worshipped except Allah alone, without partner; to Him belongs all sovereignty and praise and He is over all things omnipotent.",
        reference_en: "Sahih Muslim 2723",
        reference_ar: "صحيح مسلم ٢٧٢٣",
        target: 1,
    },
    Thikr {
        id: "evening_kalimat",
        category: AthkarCategory::Evening,
        arabic: "أَعُوذُ بِكَلِمَاتِ اللَّهِ التَّامَّاتِ مِنْ شَرِّ مَا خَلَقَ",
        transliteration: "A'udhu bikalimatillahit-tammati min sharri ma khalaq.",
        translation: "I seek refuge in the perfect words of Allah from the evil of what He has created.",
        reference_en: "Sahih Muslim 2709",
        reference_ar: "صحيح مسلم ٢٧٠٩",
        target: 3,
    },
    Thikr {
        id: "evening_radiytu",
        category: AthkarCategory::Evening,
        arabic: "رَضِيتُ بِاللَّهِ رَبًّا، وَبِالْإِسْلَامِ دِينًا، وَبِمُحَمَّدٍ صَلَّى اللَّهُ عَلَيْهِ وَسَلَّمَ نَبِيًّا",
        transliteration: "Raditu billahi Rabban, wa bil-Islami dinan, wa bi-Muhammadin (sallallahu 'alayhi wa sallam) nabiyyan.",
        translation: "I am pleased with Allah as my Lord, with Islam as my religion, and with Muhammad (peace and blessings of Allah be upon him) as my Prophet.",
        reference_en: "Sunan Abi Dawud 5072",
        reference_ar: "سنن أبي داود ٥٠٧٢",
        target: 3,
    },
    Thikr {
        id: "evening_ya_hayyu",
        category: AthkarCategory::Evening,
        arabic: "يَا حَيُّ يَا قَيُّومُ بِرَحْمَتِكَ أَسْتَغِيثُ أَصْلِحْ لِي شَأْنِي كُلَّهُ وَلَا تَكِلْنِي إِلَى نَفْسِي طَرْفَةَ عَيْنٍ",
        transliteration: "Ya Hayyu ya Qayyum, birahmatika astaghith, aslih li sha'ni kullahu wa la takilni ila nafsi tarfata 'ayn.",
        translation: "O Ever-Living, O Sustainer, in Your mercy I seek relief; rectify for me all of my affairs and do not leave me to myself even for the blink of an eye.",
        reference_en: "Al-Mustadrak (Al-Hakim 1/545); Hisn al-Muslim",
        reference_ar: "المستدرك للحاكم وحصن المسلم",
        target: 1,
    },
    // --- After-Prayer Athkar ---
    Thikr {
        id: "prayer_astaghfirullah",
        category: AthkarCategory::AfterPrayer,
        arabic: "أَسْتَغْفِرُ اللَّهَ، أَسْتَغْفِرُ اللَّهَ، أَسْتَغْفِرُ اللَّهَ. اللَّهُمَّ أَنْتَ السَّلَامُ وَمِنْكَ السَّلَامُ، تَبَارَكْتَ يَا ذَا الْجَلَالِ وَالْإِكْرَامِ",
        transliteration: "Astaghfirullah (3x). Allahumma Antas-Salamu wa minkas-salam, tabarakta ya Dhal-Jalali wal-Ikram.",
        translation: "I ask Allah for forgiveness (three times). O Allah, You are Peace and from You comes peace. Blessed are You, O Possessor of majesty and honor.",
        reference_en: "Sahih Muslim 591",
        reference_ar: "صحيح مسلم ٥٩١",
        target: 1,
    },
    Thikr {
        id: "prayer_tasbih",
        category: AthkarCategory::AfterPrayer,
        arabic: "سُبْحَانَ اللَّهِ",
        transliteration: "Subhanallah.",
        translation: "Glory be to Allah.",
        reference_en: "Sahih Muslim 597",
        reference_ar: "صحيح مسلم ٥٩٧",
        target: 33,
    },
    Thikr {
        id: "prayer_tahmid",
        category: AthkarCategory::AfterPrayer,
        arabic: "الْحَمْدُ لِلَّهِ",
        transliteration: "Alhamdulillah.",
        translation: "All praise is due to Allah.",
        reference_en: "Sahih Muslim 597",
        reference_ar: "صحيح مسلم ٥٩٧",
        target: 33,
    },
    Thikr {
        id: "prayer_takbir",
        category: AthkarCategory::AfterPrayer,
        arabic: "اللَّهُ أَكْبَرُ",
        transliteration: "Allahu Akbar.",
        translation: "Allah is the Greatest.",
        reference_en: "Sahih Muslim 597",
        reference_ar: "صحيح مسلم ٥٩٧",
        target: 33,
    },
    Thikr {
        id: "prayer_tahlil_100",
        category: AthkarCategory::AfterPrayer,
        arabic: "لَا إِلَهَ إِلَّا اللَّهُ وَحْدَهُ لَا شَرِيكَ لَهُ، لَهُ الْمُلْكُ وَلَهُ الْحَمْدُ وَهُوَ عَلَى كُلِّ شَيْءٍ قَدِيرٌ",
        transliteration: "La ilaha illallahu wahdahu la sharika lah, lahul-mulku wa lahul-hamdu wa huwa 'ala kulli shay'in qadir.",
        translation: "None has the right to be worshipped except Allah alone, without partner; to Him belongs all sovereignty and praise, and He is over all things omnipotent.",
        reference_en: "Sahih Muslim 597",
        reference_ar: "صحيح مسلم ٥٩٧",
        target: 1,
    },
    // --- Before Sleeping ---
    Thikr {
        id: "sleep_bismika",
        category: AthkarCategory::BeforeSleeping,
        arabic: "بِاسْمِكَ اللَّهُمَّ أَمُوتُ وَأَحْيَا",
        transliteration: "Bismika Allahumma amutu wa ahya.",
        translation: "In Your name, O Allah, I die and I live.",
        reference_en: "Sahih al-Bukhari 6324",
        reference_ar: "صحيح البخاري ٦٣٢٤",
        target: 1,
    },
    Thikr {
        id: "sleep_ikhlas",
        category: AthkarCategory::BeforeSleeping,
        arabic: "قُلْ هُوَ اللَّهُ أَحَدٌ ۝ اللَّهُ الصَّمَدُ ۝ لَمْ يَلِدْ وَلَمْ يُولَدْ ۝ وَلَمْ يَكُن لَّهُ كُفُوًا أَحَدٌ",
        transliteration: "Qul Huwallahu Ahad. Allahus-Samad. Lam yalid wa lam yulad. Wa lam yakun lahu kufuwan ahad.",
        translation: "Say: He is Allah, the One. Allah, the Eternal Refuge. He neither begets nor is born, nor is there to Him any equivalent.",
        reference_en: "Quran 112 (Surah al-Ikhlas); Sahih al-Bukhari 5017",
        reference_ar: "سورة الإخلاص · صحيح البخاري ٥٠١٧",
        target: 3,
    },
    Thikr {
        id: "sleep_qini",
        category: AthkarCategory::BeforeSleeping,
        arabic: "اللَّهُمَّ قِنِي عَذَابَكَ يَوْمَ تَبْعَثُ عِبَادَكَ",
        transliteration: "Allahumma qini 'adhabaka yawma tab'athu 'ibadak.",
        translation: "O Allah, protect me from Your punishment on the Day You resurrect Your servants.",
        reference_en: "Sunan Abi Dawud 5045",
        reference_ar: "سنن أبي داود ٥٠٤٥",
        target: 3,
    },
    // --- Upon Waking ---
    Thikr {
        id: "wake_alhamdulillah",
        category: AthkarCategory::UponWaking,
        arabic: "الْحَمْدُ لِلَّهِ الَّذِي أَحْيَانَا بَعْدَ مَا أَمَاتَنَا وَإِلَيْهِ النُّشُورُ",
        transliteration: "Alhamdulillahi-lladhi ahyana ba'da ma amatana wa ilayhin-nushur.",
        translation: "All praise is for Allah who gave us life after having taken it from us, and unto Him is the resurrection.",
        reference_en: "Sahih al-Bukhari 6312",
        reference_ar: "صحيح البخاري ٦٣١٢",
        target: 1,
    },
    Thikr {
        id: "wake_afani",
        category: AthkarCategory::UponWaking,
        arabic: "الْحَمْدُ لِلَّهِ الَّذِي عَافَانِي فِي جَسَدِي، وَرَدَّ عَلَيَّ رُوحِي، وَأَذِنَ لِي بِذِكْرِهِ",
        transliteration: "Alhamdulillahi-lladhi 'afani fi jasadi, wa radda 'alayya ruhi, wa adhina li bidhikrihi.",
        translation: "All praise is for Allah who restored to me my health, returned my soul to me, and permitted me to remember Him.",
        reference_en: "Jami' at-Tirmidhi 3401",
        reference_ar: "جامع الترمذي ٣٤٠١",
        target: 1,
    },
    // --- Daily General Athkar ---
    Thikr {
        id: "daily_hawqala",
        category: AthkarCategory::DailyGeneral,
        arabic: "لَا حَوْلَ وَلَا قُوَّةَ إِلَّا بِاللَّهِ",
        transliteration: "La hawla wa la quwwata illa billah.",
        translation: "There is no might nor power except with Allah.",
        reference_en: "Sahih al-Bukhari 4205; Sahih Muslim 2704",
        reference_ar: "صحيح البخاري ٤٢٠٥ ومسلم ٢٧٠٤",
        target: 10,
    },
    Thikr {
        id: "daily_kalimatan",
        category: AthkarCategory::DailyGeneral,
        arabic: "سُبْحَانَ اللَّهِ وَبِحَمْدِهِ، سُبْحَانَ اللَّهِ الْعَظِيمِ",
        transliteration: "Subhanallahi wa bihamdihi, Subhanallahil-'Azim.",
        translation: "Glory is to Allah and praise is to Him; Glory is to Allah the Tremendous.",
        reference_en: "Sahih al-Bukhari 6406",
        reference_ar: "صحيح البخاري ٦٤٠٦",
        target: 10,
    },
    Thikr {
        id: "daily_salawat",
        category: AthkarCategory::DailyGeneral,
        arabic: "اللَّهُمَّ صَلِّ وَسَلِّمْ عَلَى نَبِيِّنَا مُحَمَّدٍ",
        transliteration: "Allahumma salli wa sallim 'ala nabiyyina Muhammad.",
        translation: "O Allah, send prayers and peace upon our Prophet Muhammad.",
        reference_en: "Sahih Muslim 408 (virtue of sending blessings upon the Prophet)",
        reference_ar: "صحيح مسلم ٤٠٨ (فضل الصلاة على النبي ﷺ)",
        target: 10,
    },
    Thikr {
        id: "daily_istighfar",
        category: AthkarCategory::DailyGeneral,
        arabic: "أَسْتَغْفِرُ اللَّهَ وَأَتُوبُ إِلَيْهِ",
        transliteration: "Astaghfirullaha wa atubu ilayh.",
        translation: "I seek the forgiveness of Allah and turn to Him in repentance.",
        reference_en: "Sahih al-Bukhari 6307",
        reference_ar: "صحيح البخاري ٦٣٠٧",
        target: 100,
    },
];

/// Return all Athkar entries belonging to a specific category.
pub fn by_category(cat: AthkarCategory) -> Vec<&'static Thikr> {
    ATHKAR.iter().filter(|t| t.category == cat).collect()
}

/// Choose a context-appropriate Athkar category and rotating verified entry for the current time of day.
pub fn pick_for_moment(sec_of_day: i64, fajr_min: i32, dhuhr_min: i32, asr_min: i32, isha_min: i32, index: usize) -> (AthkarCategory, &'static Thikr) {
    let min = (sec_of_day.rem_euclid(86_400) / 60) as i32;
    let cat = if min >= fajr_min && min < dhuhr_min {
        AthkarCategory::Morning
    } else if min >= dhuhr_min && min < asr_min {
        AthkarCategory::DailyGeneral
    } else if min >= asr_min && min < isha_min {
        AthkarCategory::Evening
    } else {
        AthkarCategory::BeforeSleeping
    };
    let list = by_category(cat);
    let item = list[index % list.len()];
    (cat, item)
}

/// Persisted daily Athkar counter & favorites state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AthkarState {
    /// Gregorian date key (`YYYY-MM-DD`) that `counts` applies to.
    pub day_key: String,
    /// Current tap counts keyed by `Thikr::id`.
    pub counts: BTreeMap<String, u16>,
    /// User-starred favorite `Thikr::id`s.
    pub favorites: BTreeSet<String>,
}

impl AthkarState {
    pub fn ensure_day(&mut self, today: Date) {
        let key = format!("{:04}-{:02}-{:02}", today.y, today.m, today.d);
        if self.day_key != key {
            self.day_key = key;
            self.counts.clear();
        }
    }

    pub fn count(&self, id: &str) -> u16 {
        self.counts.get(id).copied().unwrap_or(0)
    }

    /// Increment a Thikr count up to its target (returns new count).
    pub fn tap(&mut self, today: Date, id: &str, target: u16) -> u16 {
        self.ensure_day(today);
        let entry = self.counts.entry(id.to_string()).or_insert(0);
        if *entry < target {
            *entry += 1;
        }
        *entry
    }

    /// Reset a single Thikr's count back to 0.
    pub fn reset_one(&mut self, today: Date, id: &str) {
        self.ensure_day(today);
        self.counts.remove(id);
    }

    /// Toggle favorite status for a Thikr.
    pub fn toggle_favorite(&mut self, id: &str) -> bool {
        if !self.favorites.remove(id) {
            self.favorites.insert(id.to_string());
            true
        } else {
            false
        }
    }

    pub fn is_favorite(&self, id: &str) -> bool {
        self.favorites.contains(id)
    }

    /// `(completed_entries, total_entries)` for a category on the current day.
    pub fn category_progress(&self, cat: AthkarCategory) -> (usize, usize) {
        let list = by_category(cat);
        let done = list.iter().filter(|t| self.count(t.id) >= t.target).count();
        (done, list.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_categories_have_verified_entries() {
        for cat in AthkarCategory::ALL {
            let items = by_category(cat);
            assert!(!items.is_empty(), "category {:?} must not be empty", cat);
            for item in items {
                assert!(!item.arabic.is_empty());
                assert!(!item.transliteration.is_empty());
                assert!(!item.translation.is_empty());
                assert!(!item.reference_en.is_empty());
                assert!(!item.reference_ar.is_empty());
                assert!(item.target >= 1);
            }
        }
    }

    #[test]
    fn counter_tracks_progress_and_resets_next_day() {
        let mut st = AthkarState::default();
        let d1 = Date::new(2026, 4, 1);
        let d2 = Date::new(2026, 4, 2);
        assert_eq!(st.tap(d1, "sleep_bismika", 1), 1);
        assert_eq!(st.tap(d1, "sleep_bismika", 1), 1); // capped at target
        assert!(st.toggle_favorite("sleep_bismika"));
        assert!(st.is_favorite("sleep_bismika"));
        st.ensure_day(d2);
        assert_eq!(st.count("sleep_bismika"), 0);
        // Favorites persist across days.
        assert!(st.is_favorite("sleep_bismika"));
    }

    #[test]
    fn pick_for_moment_selects_context_category_and_rotates() {
        let (c_morn, t0) = pick_for_moment(7 * 3600, 300, 740, 960, 1200, 0);
        let (_, t1) = pick_for_moment(7 * 3600, 300, 740, 960, 1200, 1);
        assert_eq!(c_morn, AthkarCategory::Morning);
        assert_ne!(t0.id, t1.id);

        assert_eq!(pick_for_moment(13 * 3600, 300, 740, 960, 1200, 0).0, AthkarCategory::DailyGeneral);
        assert_eq!(pick_for_moment(17 * 3600, 300, 740, 960, 1200, 0).0, AthkarCategory::Evening);
        assert_eq!(pick_for_moment(22 * 3600, 300, 740, 960, 1200, 0).0, AthkarCategory::BeforeSleeping);
    }
}
