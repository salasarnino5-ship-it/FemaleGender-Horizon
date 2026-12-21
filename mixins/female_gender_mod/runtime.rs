// Female Gender Mod, ported to Horizon by horizon-port from Female-Gender-Mod-5.1.1+mc26.3-fabric.jar.
// This file is both the bundle's Cargo library (its tests) and the module the bundle adds to
// the game (crate::game::port_female_gender_mod). Put the mod's own logic here, in plain Rust
// that doesn't need the game, and call it from the helpers. No `//!` comments: module payloads
// can't hold inner attributes.

/// The mod's id (its settings folder), name, version and description.
pub const ID: &str = "female_gender_mod";
pub const NAME: &str = "Female Gender Mod";
pub const VERSION: &str = "5.1.1";
pub const DESCRIPTION: &str = "Adds extra customization options to the player model by adding breasts for a more feminine appearance";

/// The mod's keys for Options > Mods: name, label, default key.
pub const KEYS: &[[&str; 3]] = &[];

/// The mod's own Java that doesn't need the game, translated to Rust by horizon-port.
/// Each Java method is here whole or not at all; the ones left out say why.
#[allow(dead_code, unused_variables, unused_mut, unused_parens, unused_imports, unreachable_code,
    non_snake_case, non_upper_case_globals, non_camel_case_types, clippy::all)]
pub mod java {
    use std::sync::{LazyLock, Mutex};

    /// A Java static that changes: one value behind a lock.
    pub struct JCell<T>(Mutex<T>);
    impl<T: Clone> JCell<T> {
        pub const fn new(v: T) -> Self {
            Self(Mutex::new(v))
        }
        pub fn get(&self) -> T {
            self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
        }
        pub fn set(&self, v: T) {
            *self.0.lock().unwrap_or_else(|e| e.into_inner()) = v;
        }
        pub fn with<R>(&self, f: impl FnOnce(&mut T) -> R) -> R {
            f(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()))
        }
    }

    /// Java's HashMap, LinkedHashMap and TreeMap. Keeps insertion order (LinkedHashMap's; HashMap's
    /// order is unspecified), or key order when made with `new_sorted` (TreeMap's).
    #[derive(Clone, Debug)]
    pub struct JMap<K, V> {
        index: std::collections::HashMap<K, usize>,
        entries: Vec<(K, V)>,
        sorted: bool,
    }
    /// Java's Map.equals: the same keys with equal values, in any order.
    impl<K: std::hash::Hash + Eq, V: PartialEq> PartialEq for JMap<K, V> {
        fn eq(&self, o: &Self) -> bool {
            self.entries.len() == o.entries.len()
                && self.entries.iter().all(|(k, v)| o.index.get(k).is_some_and(|&i| o.entries[i].1 == *v))
        }
    }
    impl<K, V> Default for JMap<K, V> {
        fn default() -> Self {
            Self { index: std::collections::HashMap::new(), entries: Vec::new(), sorted: false }
        }
    }
    impl<K: std::hash::Hash + Ord + Clone, V> JMap<K, V> {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn new_sorted() -> Self {
            Self { sorted: true, ..Self::default() }
        }
        pub fn from_iter(pairs: impl IntoIterator<Item = (K, V)>) -> Self {
            let mut m = Self::new();
            for (k, v) in pairs {
                m.insert(k, v);
            }
            m
        }
        pub fn from_iter_sorted(pairs: impl IntoIterator<Item = (K, V)>) -> Self {
            let mut m = Self::new_sorted();
            for (k, v) in pairs {
                m.insert(k, v);
            }
            m
        }
        pub fn len(&self) -> usize {
            self.entries.len()
        }
        pub fn is_empty(&self) -> bool {
            self.entries.is_empty()
        }
        pub fn clear(&mut self) {
            self.index.clear();
            self.entries.clear();
        }
        pub fn contains_key<Q: std::hash::Hash + Eq + ?Sized>(&self, k: &Q) -> bool
        where
            K: std::borrow::Borrow<Q>,
        {
            self.index.contains_key(k)
        }
        pub fn get<Q: std::hash::Hash + Eq + ?Sized>(&self, k: &Q) -> Option<&V>
        where
            K: std::borrow::Borrow<Q>,
        {
            self.index.get(k).map(|&i| &self.entries[i].1)
        }
        fn reindex(&mut self) {
            self.index.clear();
            for (i, (k, _)) in self.entries.iter().enumerate() {
                self.index.insert(k.clone(), i);
            }
        }
        fn slot(&mut self, k: K, v: V) -> usize {
            if self.sorted {
                let at = self.entries.partition_point(|e| e.0 < k);
                self.entries.insert(at, (k, v));
                self.reindex();
                at
            } else {
                self.index.insert(k.clone(), self.entries.len());
                self.entries.push((k, v));
                self.entries.len() - 1
            }
        }
        pub fn insert(&mut self, k: K, v: V) -> Option<V> {
            if let Some(&i) = self.index.get(&k) {
                return Some(std::mem::replace(&mut self.entries[i].1, v));
            }
            self.slot(k, v);
            None
        }
        pub fn remove<Q: std::hash::Hash + Eq + ?Sized>(&mut self, k: &Q) -> Option<V>
        where
            K: std::borrow::Borrow<Q>,
        {
            let i = *self.index.get(k)?;
            let (_, v) = self.entries.remove(i);
            self.reindex();
            Some(v)
        }
        /// computeIfAbsent and putIfAbsent: the value, made first when the key is missing.
        pub fn or_insert_with(&mut self, k: K, f: impl FnOnce() -> V) -> &mut V {
            let i = match self.index.get(&k) {
                Some(&i) => i,
                None => self.slot(k, f()),
            };
            &mut self.entries[i].1
        }
        pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
            self.entries.iter().map(|(k, v)| (k, v))
        }
        pub fn keys(&self) -> impl Iterator<Item = &K> {
            self.entries.iter().map(|e| &e.0)
        }
        pub fn values(&self) -> impl Iterator<Item = &V> {
            self.entries.iter().map(|e| &e.1)
        }
        pub fn clone_pairs(&self) -> Vec<(K, V)>
        where
            V: Clone,
        {
            self.entries.clone()
        }
    }

    /// Java's HashSet, LinkedHashSet and TreeSet, kept like JMap's keys.
    #[derive(Clone, Debug)]
    pub struct JSet<T>(JMap<T, ()>);
    impl<T: std::hash::Hash + Eq> PartialEq for JSet<T> {
        fn eq(&self, o: &Self) -> bool {
            self.0 == o.0
        }
    }
    impl<T> Default for JSet<T> {
        fn default() -> Self {
            Self(JMap::default())
        }
    }
    impl<T: std::hash::Hash + Ord + Clone> JSet<T> {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn new_sorted() -> Self {
            Self(JMap::new_sorted())
        }
        pub fn from_iter(items: impl IntoIterator<Item = T>) -> Self {
            let mut s = Self::new();
            for v in items {
                s.insert(v);
            }
            s
        }
        pub fn from_iter_sorted(items: impl IntoIterator<Item = T>) -> Self {
            let mut s = Self::new_sorted();
            for v in items {
                s.insert(v);
            }
            s
        }
        pub fn len(&self) -> usize {
            self.0.len()
        }
        pub fn is_empty(&self) -> bool {
            self.0.is_empty()
        }
        pub fn clear(&mut self) {
            self.0.clear();
        }
        /// True when it wasn't there yet, as Java's add.
        pub fn insert(&mut self, v: T) -> bool {
            self.0.insert(v, ()).is_none()
        }
        pub fn contains<Q: std::hash::Hash + Eq + ?Sized>(&self, v: &Q) -> bool
        where
            T: std::borrow::Borrow<Q>,
        {
            self.0.contains_key(v)
        }
        pub fn remove<Q: std::hash::Hash + Eq + ?Sized>(&mut self, v: &Q) -> bool
        where
            T: std::borrow::Borrow<Q>,
        {
            self.0.remove(v).is_some()
        }
        pub fn iter(&self) -> impl Iterator<Item = &T> {
            self.0.keys()
        }
        pub fn clone_pairs(&self) -> Vec<T> {
            self.0.keys().cloned().collect()
        }
    }

    /// The mod's data folder in Horizon, set by the hooks (game_side.rs `ensure_init`) before the mod's code runs.
    pub static J_DATA_DIR: JCell<Option<std::path::PathBuf>> = JCell::new(None);
    /// FabricLoader's config folder: the mod's data folder in Horizon (./config until the game sets it).
    pub fn j_config_dir() -> std::path::PathBuf {
        J_DATA_DIR.get().unwrap_or_else(|| std::path::PathBuf::from("config"))
    }

    /// Minecraft's RandomSource / java.util.Random: other numbers than Java's, the same ranges.
    #[derive(Clone, Debug)]
    pub struct JRandom(u64);
    impl JRandom {
        pub fn new() -> Self {
            let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0x9E37_79B9);
            Self(t | 1)
        }
        fn next(&mut self) -> u64 {
            let mut v = self.0;
            v ^= v << 13;
            v ^= v >> 7;
            v ^= v << 17;
            self.0 = v;
            v
        }
        /// 0 inclusive to n exclusive; Java throws on n <= 0.
        pub fn next_int(&mut self, n: i32) -> i32 {
            assert!(n > 0, "bound must be positive");
            (self.next() % n as u64) as i32
        }
        pub fn next_int_between(&mut self, lo: i32, hi: i32) -> i32 {
            lo + self.next_int(hi - lo)
        }
        pub fn next_float(&mut self) -> f32 {
            (self.next() >> 40) as f32 / (1u64 << 24) as f32
        }
        pub fn next_double(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
        pub fn next_boolean(&mut self) -> bool {
            self.next() & 1 == 1
        }
        pub fn next_gaussian(&mut self) -> f64 {
            let (u, v) = (self.next_double().max(1e-12), self.next_double());
            (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
        }
    }

    /// Minecraft's Identifier (`namespace:path`), which is only text.
    #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
    pub struct JIdentifier {
        pub namespace: String,
        pub path: String,
    }
    impl JIdentifier {
        pub fn new(namespace: &str, path: &str) -> Self {
            Self { namespace: namespace.to_string(), path: path.to_string() }
        }
        /// `a:b`, or `minecraft:b` without a namespace.
        pub fn parse(s: &str) -> Self {
            match s.split_once(':') {
                Some((n, p)) => Self::new(n, p),
                None => Self::new("minecraft", s),
            }
        }
        /// Identifier.tryParse: None (null) when it has characters an identifier can't.
        pub fn try_parse(s: &str) -> Option<Self> {
            let id = Self::parse(s);
            Self::try_build(&id.namespace, &id.path)
        }
        pub fn try_build(namespace: &str, path: &str) -> Option<Self> {
            let ns_ok = namespace.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '.' | '-'));
            let path_ok = path.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '.' | '-' | '/'));
            if ns_ok && path_ok { Some(Self::new(namespace, path)) } else { None }
        }
    }
    impl std::fmt::Display for JIdentifier {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "{}:{}", self.namespace, self.path)
        }
    }

    /// Java's String.equals.
    pub fn j_eq(a: &str, b: &str) -> bool {
        a == b
    }
    pub fn j_eq_ignore_case(a: &str, b: &str) -> bool {
        a.to_lowercase() == b.to_lowercase()
    }
    /// Java's String.length (in chars).
    pub fn j_len(s: &str) -> i32 {
        s.chars().count() as i32
    }
    pub fn j_char_at(s: &str, i: i32) -> char {
        s.chars().nth(i as usize).expect("charAt out of range")
    }
    /// Java's substring, by char.
    pub fn j_substring(s: &str, from: i32, to: Option<i32>) -> String {
        let n = s.chars().count() as i32;
        let to = to.unwrap_or(n);
        assert!(0 <= from && from <= to && to <= n, "substring out of range");
        s.chars().skip(from as usize).take((to - from) as usize).collect()
    }
    pub fn j_index_of(s: &str, sub: &str) -> i32 {
        s.find(sub).map_or(-1, |b| s[..b].chars().count() as i32)
    }
    pub fn j_index_of_char(s: &str, c: char) -> i32 {
        s.chars().position(|x| x == c).map_or(-1, |i| i as i32)
    }
    pub fn j_last_index_of(s: &str, sub: &str) -> i32 {
        s.rfind(sub).map_or(-1, |b| s[..b].chars().count() as i32)
    }
    /// Java's String.split on plain text: trailing empty parts dropped.
    pub fn j_split(s: &str, sep: &str) -> Vec<String> {
        let mut v: Vec<String> = s.split(sep).map(str::to_string).collect();
        while v.len() > 1 && v.last().is_some_and(|p| p.is_empty()) {
            v.pop();
        }
        v
    }
    /// Java's String.split(sep, limit) on plain text.
    pub fn j_split_limit(s: &str, sep: &str, limit: i32) -> Vec<String> {
        if limit == 0 {
            return j_split(s, sep);
        }
        if limit > 0 {
            return s.splitn(limit as usize, sep).map(str::to_string).collect();
        }
        s.split(sep).map(str::to_string).collect()
    }
    /// Java's String.compareTo: by UTF-16 unit, then by length.
    pub fn j_compare(a: &str, b: &str) -> i32 {
        let (x, y): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
        for (p, q) in x.iter().zip(y.iter()) {
            if p != q {
                return *p as i32 - *q as i32;
            }
        }
        x.len() as i32 - y.len() as i32
    }
    /// Java's String.regionMatches, by char.
    pub fn j_region_matches(s: &str, ignore_case: bool, from: i32, other: &str, other_from: i32, len: i32) -> bool {
        let (a, b): (Vec<char>, Vec<char>) = (s.chars().collect(), other.chars().collect());
        if from < 0 || other_from < 0 || from as i64 + len as i64 > a.len() as i64 || other_from as i64 + len as i64 > b.len() as i64 {
            return false;
        }
        (0..len.max(0) as usize).all(|i| {
            let (p, q) = (a[from as usize + i], b[other_from as usize + i]);
            p == q || ignore_case && (j_upper_char(p) == j_upper_char(q) || j_lower_char(p) == j_lower_char(q))
        })
    }
    /// Java's Character.toLowerCase / toUpperCase (one char).
    pub fn j_lower_char(c: char) -> char {
        let mut l = c.to_lowercase();
        if l.len() == 1 { l.next().unwrap_or(c) } else { c }
    }
    pub fn j_upper_char(c: char) -> char {
        let mut u = c.to_uppercase();
        if u.len() == 1 { u.next().unwrap_or(c) } else { c }
    }
    /// Java's Arrays.copyOfRange: past the end is filled with defaults.
    pub fn j_copy_of_range<T: Clone + Default>(a: &[T], from: usize, to: usize) -> Vec<T> {
        assert!(from <= to && from <= a.len(), "copyOfRange out of range");
        let mut v: Vec<T> = a[from..to.min(a.len())].to_vec();
        v.resize(to - from, T::default());
        v
    }
    pub fn j_hash(s: &str) -> i32 {
        s.encode_utf16().fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32))
    }
    /// Java's Boolean.parseBoolean.
    pub fn j_parse_bool(s: &str) -> bool {
        s.eq_ignore_ascii_case("true")
    }
    /// A float as Java prints it in "..." + x (1.0, not 1).
    pub fn j_float(x: f64) -> String {
        if x.is_finite() && x == x.trunc() && x.abs() < 1e7 { format!("{x:.1}") } else { format!("{x}") }
    }
    /// Java's Math.round.
    pub fn j_round_f(x: f32) -> i32 {
        (x + 0.5).floor() as i32
    }
    pub fn j_round_d(x: f64) -> i64 {
        (x + 0.5).floor() as i64
    }
    /// Java's Math.clamp / Mth.clamp (no panic when min > max).
    pub fn j_clamp<T: PartialOrd>(v: T, min: T, max: T) -> T {
        if v < min { min } else if v > max { max } else { v }
    }
    pub fn j_lerp<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<Output = T>>(d: T, a: T, b: T) -> T {
        a + d * (b - a)
    }
    pub fn j_signum_f(x: f32) -> f32 {
        if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x }
    }
    pub fn j_signum_d(x: f64) -> f64 {
        if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x }
    }
    pub fn j_wrap_degrees(x: f64) -> f64 {
        let mut v = x % 360.0;
        if v >= 180.0 {
            v -= 360.0;
        }
        if v < -180.0 {
            v += 360.0;
        }
        v
    }
    pub fn j_frac(x: f64) -> f64 {
        x - x.floor()
    }
    pub fn j_compare_f(a: f64, b: f64) -> i32 {
        a.partial_cmp(&b).map_or(0, |o| o as i32)
    }
    pub fn j_copy_of<T: Clone + Default>(a: &[T], n: usize) -> Vec<T> {
        let mut v: Vec<T> = a.iter().take(n).cloned().collect();
        v.resize(n, T::default());
        v
    }
    /// Java's System.currentTimeMillis.
    pub fn j_millis() -> i64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
    }
    /// Java's System.nanoTime: only differences mean anything.
    pub fn j_nanos() -> i64 {
        static START: LazyLock<std::time::Instant> = LazyLock::new(std::time::Instant::now);
        START.elapsed().as_nanos() as i64
    }

    /// `WildfireClientAPI` (com/wildfire/api/client/WildfireClientAPI.java)
    pub mod wildfire_client_api {
        use super::*;
        // PLAYERS: not translated, it uses EntityCache, which isn't translated (it's an interface).
        // ARMOR_STANDS: not translated, it uses EntityCache, which isn't translated (it's an interface).
        // MANNEQUINS: not translated, it uses EntityCache, which isn't translated (it's an interface).
        #[derive(Clone, Debug)]
        pub struct WildfireClientAPI {
        }
        impl WildfireClientAPI {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // WildfireClientAPI.getConfig(1): not translated, its body couldn't be read: expected `:` but found `player` (line 38).
        // WildfireClientAPI.players(0): not translated, it uses EntityCache, which isn't translated (it's an interface).
        // WildfireClientAPI.mannequins(0): not translated, it uses EntityCache, which isn't translated (it's an interface).
        // WildfireClientAPI.armorStands(0): not translated, it uses EntityCache, which isn't translated (it's an interface).
    }

    /// `GenderArmorProvider` (com/wildfire/api/data/GenderArmorProvider.java)
    pub mod gender_armor_provider {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `DataProvider`. Its static parts are below.
        pub const PREFIX: &str = "female_gender_mod/armor_data";
        // GenderArmorProvider.GenderArmorProvider(3): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
        // GenderArmorProvider.GenderArmorProvider(2): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
        // GenderArmorProvider.getName(0): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
        // GenderArmorProvider.run(1): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
        // GenderArmorProvider.addDefaults(1): not translated, it has no body.
        // GenderArmorProvider.add(2): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
        // GenderArmorProvider.add(2): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
        // GenderArmorProvider.add(2): not translated, its class isn't translated (it implements Minecraft's `DataProvider`).
    }

    /// `EntityCache` (com/wildfire/api/EntityCache.java)
    pub mod entity_cache {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // EntityCache.get(1): not translated, its class isn't translated (it's an interface).
        // EntityCache.getOrCreate(1): not translated, its class isn't translated (it's an interface).
        // EntityCache.get(1): not translated, its class isn't translated (it's an interface).
        // EntityCache.getOrCreate(1): not translated, its class isn't translated (it's an interface).
        // EntityCache.invalidate(1): not translated, its class isn't translated (it's an interface).
        // EntityCache.invalidate(1): not translated, its class isn't translated (it's an interface).
        // EntityCache.invalidateAll(0): not translated, it has no body.
        // EntityCache.invalidateIf(1): not translated, it has no body.
    }

    /// `Gender` (com/wildfire/api/Gender.java)
    pub mod gender {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // BY_ID: not translated, it uses Gender, which isn't translated (its constants carry values).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // BY_ID_CODEC: not translated, it uses Minecraft's `Codec`.
        // CODEC_OR_LEGACY: not translated, it uses Minecraft's `Codec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // Gender.Gender(4): not translated, its class isn't translated (its constants carry values).
        // Gender.getSerializedName(0): not translated, its class isn't translated (its constants carry values).
        // Gender.getTranslatedName(0): not translated, its class isn't translated (its constants carry values).
        // Gender.canHaveBreasts(0): not translated, its class isn't translated (its constants carry values).
        // Gender.next(0): not translated, its class isn't translated (its constants carry values).
        // Gender.getTranslationKey(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `IBreastArmorTexture` (com/wildfire/api/IBreastArmorTexture.java)
    pub mod i_breast_armor_texture {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // IBreastArmorTexture.textureSize(0): not translated, its class isn't translated (it's an interface).
        // IBreastArmorTexture.dimensions(0): not translated, its class isn't translated (it's an interface).
        // IBreastArmorTexture.leftUv(0): not translated, its class isn't translated (it's an interface).
        // IBreastArmorTexture.rightUv(0): not translated, its class isn't translated (it's an interface).
        // IBreastArmorTexture.uvs(0): not translated, its class isn't translated (it's an interface).
    }

    /// `IGenderArmor` (com/wildfire/api/IGenderArmor.java)
    pub mod i_gender_armor {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // IGenderArmor.coversBreasts(0): not translated, its class isn't translated (it's an interface).
        // IGenderArmor.alwaysHidesBreasts(0): not translated, its class isn't translated (it's an interface).
        // IGenderArmor.physicsResistance(0): not translated, its class isn't translated (it's an interface).
        // IGenderArmor.tightness(0): not translated, its class isn't translated (it's an interface).
        // IGenderArmor.armorStandsCopySettings(0): not translated, its class isn't translated (it's an interface).
        // IGenderArmor.texture(0): not translated, its class isn't translated (it's an interface).
    }

    /// `BreastArmorTexture` (com/wildfire/api/impl/BreastArmorTexture.java)
    pub mod breast_armor_texture {
        use super::*;
        // The class itself isn't translated: it implements `IBreastArmorTexture` (com.wildfire.api). Its static parts are below.
        // BreastArmorTexture.BreastArmorTexture(2): not translated, its class isn't translated (it implements `IBreastArmorTexture` (com.wildfire.api)).
        // BreastArmorTexture.textureSize(0): not translated, its class isn't translated (it implements `IBreastArmorTexture` (com.wildfire.api)).
        // BreastArmorTexture.uvs(0): not translated, its class isn't translated (it implements `IBreastArmorTexture` (com.wildfire.api)).
    }

    /// `EntityCacheImpl` (com/wildfire/api/impl/EntityCacheImpl.java)
    pub mod entity_cache_impl {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // EntityCacheImpl.EntityCacheImpl(2): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.EntityCacheImpl(2): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.EntityCacheImpl(1): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.get(1): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.getOrCreate(1): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.invalidate(1): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.invalidateAll(0): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.invalidateIf(1): not translated, its class isn't translated (it's generic).
        // EntityCacheImpl.cache(0): not translated, its class isn't translated (it's generic).
    }

    /// `GenderArmor` (com/wildfire/api/impl/GenderArmor.java)
    pub mod gender_armor {
        use super::*;
        // The class itself isn't translated: it implements `IGenderArmor` (com.wildfire.api). Its static parts are below.
        // GenderArmor.GenderArmor(6): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.GenderArmor(2): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.GenderArmor(3): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.physicsResistance(0): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.tightness(0): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.coversBreasts(0): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.alwaysHidesBreasts(0): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.armorStandsCopySettings(0): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
        // GenderArmor.texture(0): not translated, its class isn't translated (it implements `IGenderArmor` (com.wildfire.api)).
    }

    /// `NamedEnum` (com/wildfire/api/NamedEnum.java)
    pub mod named_enum {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // NamedEnum.getTranslatedName(0): not translated, it has no body.
    }

    /// `WildfireServerAPI` (com/wildfire/api/server/WildfireServerAPI.java)
    pub mod wildfire_server_api {
        use super::*;
        // PLAYERS: not translated, it uses EntityCache, which isn't translated (it's an interface).
        // AVATARS: not translated, it uses EntityCache, which isn't translated (it's an interface).
        #[derive(Clone, Debug)]
        pub struct WildfireServerAPI {
        }
        impl WildfireServerAPI {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // WildfireServerAPI.getConfig(1): not translated, its body couldn't be read: expected `:` but found `player` (line 23).
        // WildfireServerAPI.getConfigIfPresent(1): not translated, its body couldn't be read: expected `:` but found `player` (line 31).
        // WildfireServerAPI.players(0): not translated, it uses EntityCache, which isn't translated (it's an interface).
        // WildfireServerAPI.mannequins(0): not translated, it uses EntityCache, which isn't translated (it's an interface).
    }

    /// `BreastTypes` (com/wildfire/api/uvs/BreastTypes.java)
    pub mod breast_types {
        use super::*;
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
        pub enum BreastTypes {
            Left,
            Right,
            LeftOverlay,
            RightOverlay,
        }
        impl BreastTypes {
            pub const VALUES: [BreastTypes; 4] = [BreastTypes::Left, BreastTypes::Right, BreastTypes::LeftOverlay, BreastTypes::RightOverlay, ];
            /// Java's `name()`.
            pub fn java_name(self) -> &'static str {
                match self {
                    BreastTypes::Left => "LEFT",
                    BreastTypes::Right => "RIGHT",
                    BreastTypes::LeftOverlay => "LEFT_OVERLAY",
                    BreastTypes::RightOverlay => "RIGHT_OVERLAY",
                }
            }
            /// Java's `valueOf`: panics on a name that isn't one, as Java throws.
            pub fn value_of(name: &str) -> Self {
                match name {
                    "LEFT" => BreastTypes::Left,
                    "RIGHT" => BreastTypes::Right,
                    "LEFT_OVERLAY" => BreastTypes::LeftOverlay,
                    "RIGHT_OVERLAY" => BreastTypes::RightOverlay,
                    _ => panic!("No enum constant {name}"),
                }
            }
        }
        impl BreastTypes {
            // BreastTypes.isLeft(0): not translated, `this` used as a value.
        }
    }

    /// `FaceDirection` (com/wildfire/api/uvs/FaceDirection.java)
    pub mod face_direction {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // FaceDirection.FaceDirection(1): not translated, its class isn't translated (its constants carry values).
        // FaceDirection.getSerializedName(0): not translated, its class isn't translated (its constants carry values).
        // FaceDirection.getTranslationKey(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `UVDirection` (com/wildfire/api/uvs/UVDirection.java)
    pub mod uv_direction {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // BY_ID: not translated, it uses UVDirection, which isn't translated (its constants carry values).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // UVDirection.UVDirection(3): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getFaceColor(1): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getUnitVector(0): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getDirection(1): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getDirectionText(1): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getShortTranslationKey(0): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getShortName(0): not translated, its class isn't translated (its constants carry values).
        // UVDirection.getSerializedName(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `UVLayout` (com/wildfire/api/uvs/UVLayout.java)
    pub mod uv_layout {
        use super::*;
        // The class itself isn't translated: it uses `EnumMap` (java.util). Its static parts are below.
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // MUTABLE_CONFIG_CODEC: not translated, it uses Minecraft's `Codec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // UVLayout.UVLayout(1): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.UVLayout(5): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.UVLayout(0): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.fillMissing(0): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.put(2): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.get(1): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.has(1): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.getQuads(0): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.getAllSides(0): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.copy(0): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.equals(1): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.hashCode(0): not translated, its class isn't translated (it uses `EnumMap` (java.util)).
        // UVLayout.createImmutable(1): not translated, it uses Immutable, which isn't translated (it extends `UVLayout`).
    }

    /// `UVLayout.Immutable` (com/wildfire/api/uvs/UVLayout.java)
    pub mod uv_layout_immutable {
        use super::*;
        // The class itself isn't translated: it extends `UVLayout`. Its static parts are below.
        // UVLayout.Immutable.Immutable(1): not translated, its class isn't translated (it extends `UVLayout`).
        // UVLayout.Immutable.put(2): not translated, its class isn't translated (it extends `UVLayout`).
    }

    /// `UVMap` (com/wildfire/api/uvs/UVMap.java)
    pub mod uv_map {
        use super::*;
        // The class itself isn't translated: it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util)). Its static parts are below.
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // UVMap.UVMap(2): not translated, its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))).
        // UVMap.left(0): not translated, its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))).
        // UVMap.right(0): not translated, its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))).
    }

    /// `UVQuad` (com/wildfire/api/uvs/UVQuad.java)
    pub mod uv_quad {
        use super::*;
        pub static UNUSED: LazyLock<uv_quad::UVQuad> = LazyLock::new(|| uv_quad::UVQuad::new(0, 0, 0, 0));
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // LEGACY_CONFIG_CODEC: not translated, it uses Minecraft's `Codec`.
        // OR_LEGACY: not translated, it uses Minecraft's `Codec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        #[derive(Clone, Debug, PartialEq)]
        pub struct UVQuad {
            pub x1: i32,
            pub y1: i32,
            pub x2: i32,
            pub y2: i32,
        }
        impl UVQuad {
            pub fn new(x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
                let mut s = Self { x1: x1, y1: y1, x2: x2, y2: y2 };
                s.x1 = x1;
                s.y1 = y1;
                s.x2 = x2;
                s.y2 = y2;
                s
            }
            pub fn add_x1(&self, x1: i32) -> uv_quad::UVQuad {
                return uv_quad::UVQuad::new(self.x1 + x1, self.y1, self.x2, self.y2);
            }
            pub fn add_y1(&self, y1: i32) -> uv_quad::UVQuad {
                return uv_quad::UVQuad::new(self.x1, self.y1 + y1, self.x2, self.y2);
            }
            pub fn add_x2(&self, x2: i32) -> uv_quad::UVQuad {
                return uv_quad::UVQuad::new(self.x1, self.y1, self.x2 + x2, self.y2);
            }
            pub fn add_y2(&self, y2: i32) -> uv_quad::UVQuad {
                return uv_quad::UVQuad::new(self.x1, self.y1, self.x2, self.y2 + y2);
            }
            pub fn to_int_list(&self) -> Vec<i32> {
                return vec![self.x1, self.y1, self.x2, self.y2];
            }
            pub fn x1(&self) -> i32 {
                return self.x1;
            }
            pub fn y1(&self) -> i32 {
                return self.y1;
            }
            pub fn x2(&self) -> i32 {
                return self.x2;
            }
            pub fn y2(&self) -> i32 {
                return self.y2;
            }
        }
        // UVQuad.fromIntList(1): not translated, it calls `Preconditions` (com.google.common.base).checkArgument.
    }

    /// `WildfireAPI` (com/wildfire/api/WildfireAPI.java)
    pub mod wildfire_api {
        use super::*;
        pub const MODID: &str = "female_gender_mod";
        // VEC2I_LEGACY_CODEC: not translated, it uses Minecraft's `Codec`.
        // VECTOR_2I_CODEC: not translated, it uses Minecraft's `Codec`.
        #[derive(Clone, Debug)]
        pub struct WildfireAPI {
        }
        impl WildfireAPI {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
    }

    /// `ClientHelper` (com/wildfire/client/ClientHelper.java)
    pub mod client_helper {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ClientHelper.femaleHurt(0): not translated, it has no body.
        // ClientHelper.hurtSound(1): not translated, its class isn't translated (it's an interface).
        // ClientHelper.getRenderState(1): not translated, it has no body.
        // ClientHelper.shouldOverlayHurtSound(1): not translated, its class isn't translated (it's an interface).
    }

    /// `BulkFetch` (com/wildfire/client/cloud/BulkFetch.java)
    pub mod bulk_fetch {
        use super::*;
        // The class itself isn't translated: it uses `UUID` (java.util). Its static parts are below.
        // BulkFetch.BulkFetch(2): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // BulkFetch.success(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // BulkFetch.users(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
    }

    /// `CloudAuth` (com/wildfire/client/cloud/CloudAuth.java)
    pub mod cloud_auth {
        use super::*;
        // The class itself isn't translated: it uses `UUID` (java.util). Its static parts are below.
        pub static AUTH_INVALIDATION_ADJUSTMENT: LazyLock<std::time::Duration> = LazyLock::new(|| std::time::Duration::from_secs((30i64) as u64));
        // CloudAuth.CloudAuth(4): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // CloudAuth.isExpired(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // CloudAuth.isInvalidForClientPlayer(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // CloudAuth.success(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // CloudAuth.token(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // CloudAuth.account(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // CloudAuth.expires(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
    }

    /// `CloudSync` (com/wildfire/client/cloud/CloudSync.java)
    pub mod cloud_sync {
        use super::*;
        // lastSync: not translated, it uses `Instant` (java.time).
        // fetchErrors: not translated, it uses `Instant` (java.time).
        // disableFetchingUntil: not translated, it uses `Instant` (java.time).
        // auth: not translated, it uses CloudAuth, which isn't translated (it uses `UUID` (java.util)).
        // AUTH_LOCK: not translated, it uses `Object`.
        // SYNC_LOCK: not translated, it uses `Object`.
        // EXECUTOR: not translated, it calls Minecraft's `Util`.ioPool.
        // GSON: not translated, Gson.registerTypeAdapter.
        // CLIENT: not translated, a lambda.
        // USER_AGENT: not translated, it creates `StringJoiner` (java.util).
        // QUEUED: not translated, it uses `Queue` (java.util).
        // FETCH_CACHE: not translated, it uses `Cache` (com.google.common.cache).
        pub const DEFAULT_CLOUD_URL: &str = "https://wfgm.celestialfault.dev/v2";
        pub static SYNC_COOLDOWN: LazyLock<std::time::Duration> = LazyLock::new(|| std::time::Duration::from_secs((10i64) as u64));
        #[derive(Clone, Debug)]
        pub struct CloudSync {
        }
        impl CloudSync {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // CloudSync.syncOnCooldown(0): not translated, it uses CloudSync.lastSync, which isn't translated (it uses `Instant` (java.time)).
        // CloudSync.unavailableReason(0): not translated, it uses SyncUnavailable, which isn't translated (its constants carry values).
        // CloudSync.isAvailable(0): not translated, it calls CloudSync.unavailableReason, which isn't translated.
        // CloudSync.isEnabled(0): not translated, it calls CloudSync.isAvailable, which isn't translated.
        // CloudSync.getCloudServer(0): not translated, it uses ConfigValue, which isn't translated (it's an interface).
        // CloudSync.markFetchError(0): not translated, it uses CloudSync.fetchErrors, which isn't translated (it uses `Instant` (java.time)).
        // CloudSync.isFetchingDisabled(1): not translated, it calls CloudSync.isAvailable, which isn't translated.
        // CloudSync.createRequest(1): not translated, it uses `Builder` (java.net.http.HttpClient).
        // CloudSync.generateServerId(0): not translated, it uses `BigInteger` (java.math).
        // CloudSync.getAuthToken(0): not translated, it uses Minecraft's `Minecraft`.
        // CloudSync.sync(1): not translated, it uses `Void`.
        // CloudSync.syncInternal(2): not translated, it uses `Void`.
        // CloudSync.deleteProfile(1): not translated, it uses `Void`.
        // CloudSync.getProfile(1): not translated, it uses `UUID` (java.util).
        // CloudSync.getProfile(2): not translated, it uses `UUID` (java.util).
        // CloudSync.getMultiple(1): not translated, it uses `UUID` (java.util).
        // CloudSync.queueFetch(1): not translated, it uses `UUID` (java.util).
        // CloudSync.sendNextQueueBatch(0): not translated, it uses CloudSync.QUEUED, which isn't translated (it uses `Queue` (java.util)).
    }

    /// `CloudUtils` (com/wildfire/client/cloud/CloudUtils.java)
    pub mod cloud_utils {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct CloudUtils {
        }
        impl CloudUtils {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // CloudUtils.checkForSessionTampering(0): not translated, it uses Minecraft's `Minecraft`.
    }

    /// `QueuedFetch` (com/wildfire/client/cloud/QueuedFetch.java)
    pub mod queued_fetch {
        use super::*;
        // The class itself isn't translated: it uses `UUID` (java.util). Its static parts are below.
        // QueuedFetch.QueuedFetch(2): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // QueuedFetch.uuid(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // QueuedFetch.future(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
    }

    /// `SyncingTooFrequentlyException` (com/wildfire/client/cloud/SyncingTooFrequentlyException.java)
    pub mod syncing_too_frequently_exception {
        use super::*;
        // The class itself isn't translated: it extends `RuntimeException`. Its static parts are below.
    }

    /// `SyncLog` (com/wildfire/client/cloud/SyncLog.java)
    pub mod sync_log {
        use super::*;
        // SYNC_LOG: not translated, it uses Entry, which isn't translated (it uses Minecraft's `Component`).
        #[derive(Clone, Debug)]
        pub struct SyncLog {
        }
        impl SyncLog {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // SyncLog.verbosity(0): not translated, it uses SyncVerbosity, which isn't translated (its constants carry values).
        // SyncLog.add(2): not translated, it uses WildfireLang, which isn't translated (its constants carry values).
        // SyncLog.add(1): not translated, it uses WildfireLang, which isn't translated (its constants carry values).
    }

    /// `SyncLog.Entry` (com/wildfire/client/cloud/SyncLog.java)
    pub mod sync_log_entry {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `Component`. Its static parts are below.
        pub const NEW_COLOR: i32 = -16711936;
        pub const OLD_COLOR: i32 = -13328128;
        // SyncLog.Entry.Entry(2): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // SyncLog.Entry.color(0): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // SyncLog.Entry.text(0): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // SyncLog.Entry.timestamp(0): not translated, its class isn't translated (it uses Minecraft's `Component`).
    }

    /// `SyncUnavailable` (com/wildfire/client/cloud/SyncUnavailable.java)
    pub mod sync_unavailable {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // SyncUnavailable.SyncUnavailable(1): not translated, its class isn't translated (its constants carry values).
        // SyncUnavailable.text(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `ClientCommandHelper` (com/wildfire/client/command/ClientCommandHelper.java)
    pub mod client_command_helper {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ClientCommandHelper.getLevel(1): not translated, it has no body.
        // ClientCommandHelper.getPlayer(1): not translated, it has no body.
        // ClientCommandHelper.getMinecraft(1): not translated, it has no body.
    }

    /// `WildfireClientCommand` (com/wildfire/client/command/WildfireClientCommand.java)
    pub mod wildfire_client_command {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // WildfireClientCommand.WildfireClientCommand(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.register(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.openConfig(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.openFirstTime(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.getEntityLookingAt(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.setLogLevel(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.getUsers(1): not translated, its class isn't translated (it's generic).
        // WildfireClientCommand.dump(3): not translated, it's generic.
        // WildfireClientCommand.invalidateCache(1): not translated, its class isn't translated (it's generic).
    }

    /// `ClientConfig` (com/wildfire/client/config/ClientConfig.java)
    pub mod client_config {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ClientConfig.config(0): not translated, an instance field used from a static method.
        // ClientConfig.current(0): not translated, it has no body.
        // ClientConfig.load(1): not translated, it has no body.
        // ClientConfig.save(0): not translated, it has no body.
        // ClientConfig.displayOwnNameTag(0): not translated, it has no body.
    }

    /// `ClientConfigInstance` (com/wildfire/client/config/ClientConfigInstance.java)
    pub mod client_config_instance {
        use super::*;
        // The class itself isn't translated: it uses ConfigValue, which isn't translated (it's an interface). Its static parts are below.
        // FIRST_TIME_LOAD: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // SHOW_TOAST: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // PLAYER_LIST_MODE: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // ARMOR_STAT: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // HIDE_OWN_CONTRIBUTOR_TAG: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // ClientConfigInstance.ClientConfigInstance(7): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.firstTimeLoad(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.showToast(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.armorStat(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.playerListMode(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.hideOwnContributorTag(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.cloudSync(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ClientConfigInstance.overrides(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
    }

    /// `CloudSyncConfig` (com/wildfire/client/config/CloudSyncConfig.java)
    pub mod cloud_sync_config {
        use super::*;
        // The class itself isn't translated: it uses ConfigValue, which isn't translated (it's an interface). Its static parts are below.
        // CLOUD_SYNC_ENABLED: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // AUTOMATIC_CLOUD_SYNC: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // CLOUD_SERVER: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // SYNC_VERBOSITY: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // CODEC: not translated, it uses Minecraft's `MapCodec`.
        // CloudSyncConfig.CloudSyncConfig(4): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // CloudSyncConfig.enabled(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // CloudSyncConfig.automatic(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // CloudSyncConfig.server(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // CloudSyncConfig.logVerbosity(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
    }

    /// `ConfigOverrides` (com/wildfire/client/config/ConfigOverrides.java)
    pub mod config_overrides {
        use super::*;
        // The class itself isn't translated: it uses ConfigValue, which isn't translated (it's an interface). Its static parts are below.
        // ARMOR_PHYSICS_OVERRIDE: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // DISABLE_RENDERING: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // DISABLE_SOUND_REPLACEMENT: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // CODEC: not translated, it uses Minecraft's `MapCodec`.
        // ConfigOverrides.ConfigOverrides(3): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ConfigOverrides.armorPhysics(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ConfigOverrides.disableRendering(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // ConfigOverrides.disableSoundReplacement(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
    }

    /// `JsonClientConfig` (com/wildfire/client/config/JsonClientConfig.java)
    pub mod json_client_config {
        use super::*;
        // The class itself isn't translated: it implements `ClientConfig`. Its static parts are below.
        // JsonClientConfig.JsonClientConfig(0): not translated, its class isn't translated (it implements `ClientConfig`).
        // JsonClientConfig.current(0): not translated, its class isn't translated (it implements `ClientConfig`).
        // JsonClientConfig.load(1): not translated, its class isn't translated (it implements `ClientConfig`).
        // JsonClientConfig.save(0): not translated, its class isn't translated (it implements `ClientConfig`).
        // JsonClientConfig.displayOwnNameTag(0): not translated, its class isn't translated (it implements `ClientConfig`).
    }

    /// `Contributor` (com/wildfire/client/contributors/Contributor.java)
    pub mod contributor {
        use super::*;
        // The class itself isn't translated: it uses Role, which isn't translated (its constants carry values). Its static parts are below.
        // DEFAULT_COLOR: not translated, it uses Minecraft's `TextColor`.
        // Contributor.Contributor(3): not translated, its class isn't translated (it uses Role, which isn't translated (its constants carry values)).
        // Contributor.getColor(0): not translated, its class isn't translated (it uses Role, which isn't translated (its constants carry values)).
        // Contributor.asText(0): not translated, its class isn't translated (it uses Role, which isn't translated (its constants carry values)).
        // Contributor.name(0): not translated, its class isn't translated (it uses Role, which isn't translated (its constants carry values)).
        // Contributor.role(0): not translated, its class isn't translated (it uses Role, which isn't translated (its constants carry values)).
        // Contributor.showInCredits(0): not translated, its class isn't translated (it uses Role, which isn't translated (its constants carry values)).
    }

    /// `Contributor.Role` (com/wildfire/client/contributors/Contributor.java)
    pub mod contributor_role {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // Contributor.Role.Role(2): not translated, its class isn't translated (its constants carry values).
        // Contributor.Role.Role(2): not translated, its class isn't translated (its constants carry values).
        // Contributor.Role.Role(1): not translated, its class isn't translated (its constants carry values).
        // Contributor.Role.getColor(0): not translated, its class isn't translated (its constants carry values).
        // Contributor.Role.withColor(1): not translated, its class isn't translated (its constants carry values).
        // Contributor.Role.shortName(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `Contributors` (com/wildfire/client/contributors/Contributors.java)
    pub mod contributors {
        use super::*;
        // CREATOR_UUID: not translated, it uses `UUID` (java.util).
        // CONTRIBUTORS: not translated, it uses `UUID` (java.util).
        #[derive(Clone, Debug)]
        pub struct Contributors {
        }
        impl Contributors {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // Contributors.getContributors(0): not translated, it uses `UUID` (java.util).
        // Contributors.getContributorUUIDs(0): not translated, it uses `UUID` (java.util).
        // Contributors.map(2): not translated, it's generic.
        // Contributors.getRole(1): not translated, it uses Role, which isn't translated (its constants carry values).
        // Contributors.getNametag(1): not translated, it uses Minecraft's `Component`.
        // Contributors.getColor(1): not translated, it uses Minecraft's `TextColor`.
        // Contributors.addContributor(4): not translated, it uses Role, which isn't translated (its constants carry values).
        // Contributors.addContributor(3): not translated, it uses Role, which isn't translated (its constants carry values).
    }

    /// `UUIDPattern` (com/wildfire/client/contributors/UUIDPattern.java)
    pub mod uuid_pattern {
        use super::*;
        // The class itself isn't translated: it's an annotation. Its static parts are below.
    }

    /// `FakeGUIPlayer` (com/wildfire/client/gui/FakeGUIPlayer.java)
    pub mod fake_gui_player {
        use super::*;
        // The class itself isn't translated: it uses `UUID` (java.util). Its static parts are below.
        // FEMALE_CHANGES: not translated, it uses `AvatarConfig` (com.wildfire.common.entities.avatars).
        // FakeGUIPlayer.FakeGUIPlayer(4): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.FakeGUIPlayer(3): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.getEntity(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.getUUID(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.getName(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.getRole(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.getRoleOrGeneric(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.getDescription(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.tick(0): not translated, its class isn't translated (it uses `UUID` (java.util)).
        // FakeGUIPlayer.createPlayerSupplier(3): not translated, its body couldn't be read: an assert.
        // FakeGUIPlayer.loadFromCloud(3): not translated, it uses `UUID` (java.util).
    }

    /// `FakeGUIPlayer.GUIMannequin` (com/wildfire/client/gui/FakeGUIPlayer.java)
    pub mod fake_gui_player_gui_mannequin {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `ClientMannequin`. Its static parts are below.
        // FakeGUIPlayer.GUIMannequin.GUIMannequin(3): not translated, its class isn't translated (it extends Minecraft's `ClientMannequin`).
        // FakeGUIPlayer.GUIMannequin.applyLoadedSkin(0): not translated, its class isn't translated (it extends Minecraft's `ClientMannequin`).
        // FakeGUIPlayer.GUIMannequin.getProfile(0): not translated, its class isn't translated (it extends Minecraft's `ClientMannequin`).
    }

    /// `IFancyFontRenderer` (com/wildfire/client/gui/IFancyFontRenderer.java)
    pub mod i_fancy_font_renderer {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // IFancyFontRenderer.font(0): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.getTimeOpened(0): not translated, it has no body.
        // IFancyFontRenderer.drawScrollingString(9): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScrollingString(10): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScrollingString(10): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScrollingString(11): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScrollingString(9): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScrollingString(10): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScaledScrollingString(10): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScaledScrollingString(11): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScaledScrollingString(10): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.drawScaledScrollingString(11): not translated, its class isn't translated (it's an interface).
        // IFancyFontRenderer.prepScrollingString(9): not translated, it uses Minecraft's `GuiGraphicsExtractor`.
        // IFancyFontRenderer.getOverflowedBy(3): not translated, it uses Minecraft's `Font`.
        // IFancyFontRenderer.prepTextScale(5): not translated, it uses `Matrix3x2fStack` (org.joml).
        // IFancyFontRenderer.drawCenteredTextWrapped(6): not translated, its class isn't translated (it's an interface).
    }

    /// `IFancyFontRenderer.TextAlignment` (com/wildfire/client/gui/IFancyFontRenderer.java)
    pub mod i_fancy_font_renderer_text_alignment {
        use super::*;
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
        pub enum TextAlignment {
            Left,
            Center,
            Right,
            Relative,
        }
        impl TextAlignment {
            pub const VALUES: [TextAlignment; 4] = [TextAlignment::Left, TextAlignment::Center, TextAlignment::Right, TextAlignment::Relative, ];
            /// Java's `name()`.
            pub fn java_name(self) -> &'static str {
                match self {
                    TextAlignment::Left => "LEFT",
                    TextAlignment::Center => "CENTER",
                    TextAlignment::Right => "RIGHT",
                    TextAlignment::Relative => "RELATIVE",
                }
            }
            /// Java's `valueOf`: panics on a name that isn't one, as Java throws.
            pub fn value_of(name: &str) -> Self {
                match name {
                    "LEFT" => TextAlignment::Left,
                    "CENTER" => TextAlignment::Center,
                    "RIGHT" => TextAlignment::Right,
                    "RELATIVE" => TextAlignment::Relative,
                    _ => panic!("No enum constant {name}"),
                }
            }
        }
        impl TextAlignment {
            // IFancyFontRenderer.TextAlignment.getTarget(4): not translated, it uses Minecraft's `Font`.
        }
    }

    /// `BaseWildfireScreen` (com/wildfire/client/gui/screen/BaseWildfireScreen.java)
    pub mod base_wildfire_screen {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `Screen`. Its static parts are below.
        pub const ENTITY_SCALE: f32 = 0.0625f32;
        // BaseWildfireScreen.BaseWildfireScreen(3): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.addButton(1): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.addSlider(1): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.getEntity(0): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.save(0): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.init(0): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.getTimeOpened(0): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.isPauseScreen(0): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.onClose(0): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.renderPlayerInFrame(5): not translated, its class isn't translated (it extends Minecraft's `Screen`).
        // BaseWildfireScreen.getEntityScale(2): not translated, it uses Minecraft's `LivingEntity`.
        // BaseWildfireScreen.getEntityScale(3): not translated, it uses Minecraft's `LivingEntity`.
        // BaseWildfireScreen.guiTextured(0): not translated, it uses Minecraft's `RenderPipeline`.
    }

    /// `WardrobeBrowserScreen` (com/wildfire/client/gui/screen/WardrobeBrowserScreen.java)
    pub mod wardrobe_browser_screen {
        use super::*;
        // The class itself isn't translated: it extends `BaseWildfireScreen`. Its static parts are below.
        pub static BACKGROUND_MALE: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/wardrobe_bg_male.png"));
        pub static BACKGROUND_FEMALE: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/wardrobe_bg_female.png"));
        pub static BACKGROUND_OTHER: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/wardrobe_bg_other.png"));
        pub static TXTR_RIBBON: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("bc_ribbon"));
        pub static CLOUD_ICON: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("cloud"));
        // isBreastCancerAwarenessMonth: not translated, it calls `ZonedDateTime` (java.time).now.
        // WardrobeBrowserScreen.WardrobeBrowserScreen(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WardrobeBrowserScreen.create(2): not translated, it uses BaseWildfireScreen, which isn't translated (it extends Minecraft's `Screen`).
        // WardrobeBrowserScreen.open(2): not translated, it's overloaded with the same number of parameters.
        // WardrobeBrowserScreen.open(2): not translated, it's overloaded with the same number of parameters.
        // WardrobeBrowserScreen.init(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WardrobeBrowserScreen.extractBackground(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WardrobeBrowserScreen.extractRenderState(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WardrobeBrowserScreen.drawCreatorContributorText(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
    }

    /// `WildfireBreastCustomizationScreen` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java)
    pub mod wildfire_breast_customization_screen {
        use super::*;
        // The class itself isn't translated: it extends `BaseWildfireScreen`. Its static parts are below.
        pub const FULL_WIDTH: i32 = 166;
        pub const HALF_WIDTH: i32 = 81;
        // ENABLED: not translated, it uses Minecraft's `Component`.
        // DISABLED: not translated, it uses Minecraft's `Component`.
        pub static BACKGROUND_FEMALE: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/breast_customization.png"));
        pub static BACKGROUND_OTHER: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/breast_customization_other.png"));
        pub static BACKGROUND_CUSTOMIZATION: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/tabs/breast_customization_tab.png"));
        pub static BACKGROUND_PHYSICS: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/tabs/breast_physics_tab.png"));
        pub static BACKGROUND_MISC: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/tabs/miscellaneous_tab.png"));
        // WildfireBreastCustomizationScreen.WildfireBreastCustomizationScreen(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastCustomizationScreen.init(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastCustomizationScreen.removed(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastCustomizationScreen.disableJump(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastCustomizationScreen.initCustomizationTab(1): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastCustomizationScreen.initPhysicsTab(1): not translated, its body couldn't be read: `var`.
        // WildfireBreastCustomizationScreen.initMiscTab(1): not translated, its body couldn't be read: `var`.
        // WildfireBreastCustomizationScreen.extractBackground(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastCustomizationScreen.mouseReleased(1): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
    }

    /// `WildfireBreastCustomizationScreen.Tab` (com/wildfire/client/gui/screen/WildfireBreastCustomizationScreen.java)
    pub mod wildfire_breast_customization_screen_tab {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // WildfireBreastCustomizationScreen.Tab.Tab(2): not translated, its class isn't translated (its constants carry values).
    }

    /// `WildfireBreastUVEditorScreen` (com/wildfire/client/gui/screen/WildfireBreastUVEditorScreen.java)
    pub mod wildfire_breast_uv_editor_screen {
        use super::*;
        // The class itself isn't translated: it extends `BaseWildfireScreen`. Its static parts are below.
        pub static TEXTURE_ADD: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("widgets/add"));
        pub static TEXTURE_SUBTRACT: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("widgets/subtract"));
        pub const SIDEBAR_WIDTH: i32 = 180;
        pub const TEXTURE_DRAW_WIDTH: i32 = 196;
        pub const TEXTURE_SOURCE_WIDTH: i32 = 64;
        pub const UV_WINDOW_SCALE_FACTOR: f32 = 3.0625f32;
        // WildfireBreastUVEditorScreen.WildfireBreastUVEditorScreen(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.init(0): not translated, its body couldn't be read: an assert.
        // WildfireBreastUVEditorScreen.selectBreastUVMap(1): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.extractBackground(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.tick(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.extractRenderState(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.drawFaceBorders(5): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.mouseClicked(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireBreastUVEditorScreen.getPositionIncrement(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
    }

    /// `WildfireCloudSyncScreen` (com/wildfire/client/gui/screen/WildfireCloudSyncScreen.java)
    pub mod wildfire_cloud_sync_screen {
        use super::*;
        // The class itself isn't translated: it extends `BaseWildfireScreen`. Its static parts are below.
        pub static BACKGROUND: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/sync_bg_v2.png"));
        // ENABLED: not translated, it uses Minecraft's `Component`.
        // DISABLED: not translated, it uses Minecraft's `Component`.
        // WildfireCloudSyncScreen.WildfireCloudSyncScreen(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCloudSyncScreen.init(0): not translated, its body couldn't be read: `var`.
        // WildfireCloudSyncScreen.sync(1): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCloudSyncScreen.delete(1): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCloudSyncScreen.extractBackground(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCloudSyncScreen.extractRenderState(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCloudSyncScreen.removed(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
    }

    /// `WildfireCreditsScreen` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java)
    pub mod wildfire_credits_screen {
        use super::*;
        // The class itself isn't translated: it extends `BaseWildfireScreen`. Its static parts are below.
        pub static CREDIT_CONTAINER: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("credits/credit_container"));
        pub static CREDIT_OUTLINE: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("credits/credit_outline"));
        pub static BUTTON_CONTAINER: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("credits/button_container"));
        pub static TAB_CONTAINER: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("credits/tab_container"));
        pub const BOXES_PER_PAGE: i32 = 12;
        // WildfireCreditsScreen.WildfireCreditsScreen(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCreditsScreen.init(0): not translated, its body couldn't be read: `var`.
        // WildfireCreditsScreen.extractBackground(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCreditsScreen.tick(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCreditsScreen.getTotalPages(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCreditsScreen.getActiveBoxes(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireCreditsScreen.extractRenderState(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
    }

    /// `WildfireCreditsScreen.Category` (com/wildfire/client/gui/screen/WildfireCreditsScreen.java)
    pub mod wildfire_credits_screen_category {
        use super::*;
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
        pub enum Category {
            General,
            Translators,
        }
        impl Category {
            pub const VALUES: [Category; 2] = [Category::General, Category::Translators, ];
            /// Java's `name()`.
            pub fn java_name(self) -> &'static str {
                match self {
                    Category::General => "GENERAL",
                    Category::Translators => "TRANSLATORS",
                }
            }
            /// Java's `valueOf`: panics on a name that isn't one, as Java throws.
            pub fn value_of(name: &str) -> Self {
                match name {
                    "GENERAL" => Category::General,
                    "TRANSLATORS" => Category::Translators,
                    _ => panic!("No enum constant {name}"),
                }
            }
        }
    }

    /// `WildfireFirstTimeSetupScreen` (com/wildfire/client/gui/screen/WildfireFirstTimeSetupScreen.java)
    pub mod wildfire_first_time_setup_screen {
        use super::*;
        // The class itself isn't translated: it extends `BaseWildfireScreen`. Its static parts are below.
        // DESCRIPTION: not translated, it uses Minecraft's `Component`.
        // NOTICE: not translated, it uses Minecraft's `Component`.
        pub const SCREEN_WIDTH: i32 = 274;
        // ENABLE_CLOUD_SYNCING: not translated, it uses Minecraft's `Component`.
        // DISABLE_CLOUD_SYNCING: not translated, it uses Minecraft's `Component`.
        pub static BACKGROUND: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("textures/gui/first_time_bg.png"));
        // keiraUUID: not translated, it uses `UUID` (java.util).
        // WildfireFirstTimeSetupScreen.WildfireFirstTimeSetupScreen(2): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireFirstTimeSetupScreen.init(0): not translated, its body couldn't be read: `var`.
        // WildfireFirstTimeSetupScreen.doInitialSync(0): not translated, its body couldn't be read: an assert.
        // WildfireFirstTimeSetupScreen.extractBackground(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireFirstTimeSetupScreen.tick(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireFirstTimeSetupScreen.extractRenderState(4): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
        // WildfireFirstTimeSetupScreen.removed(0): not translated, its class isn't translated (it extends `BaseWildfireScreen`).
    }

    /// `SyncedPlayerList` (com/wildfire/client/gui/SyncedPlayerList.java)
    pub mod synced_player_list {
        use super::*;
        pub static TICKS: JCell<i32> = JCell::new(0);
        // syncedPlayers: not translated, it uses SyncedPlayer, which isn't translated (it uses Minecraft's `TextColor`).
        pub static TIME_STARTED: JCell<i64> = JCell::new(-1i64);
        // FALLBACK_FONT_RENDERER: not translated, it uses IFancyFontRenderer, which isn't translated (it's an interface).
        #[derive(Clone, Debug)]
        pub struct SyncedPlayerList {
        }
        impl SyncedPlayerList {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        pub fn reset_timer() {
            synced_player_list::TIME_STARTED.set(-1i64);
        }
        // SyncedPlayerList.drawSyncedPlayers(1): not translated, it uses Minecraft's `GuiGraphicsExtractor`.
        // SyncedPlayerList.drawSyncedPlayers(4): not translated, it uses IFancyFontRenderer, which isn't translated (it's an interface).
        // SyncedPlayerList.onTick(1): not translated, it uses Minecraft's `Minecraft`.
        // SyncedPlayerList.getTabOverlayMaxLineWidth(1): not translated, it uses Minecraft's `Minecraft`.
    }

    /// `SyncedPlayerList.SyncedPlayer` (com/wildfire/client/gui/SyncedPlayerList.java)
    pub mod synced_player_list_synced_player {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `TextColor`. Its static parts are below.
        // SyncedPlayerList.SyncedPlayer.SyncedPlayer(3): not translated, its class isn't translated (it uses Minecraft's `TextColor`).
        // SyncedPlayerList.SyncedPlayer.coloredName(0): not translated, its class isn't translated (it uses Minecraft's `TextColor`).
        // SyncedPlayerList.SyncedPlayer.name(0): not translated, its class isn't translated (it uses Minecraft's `TextColor`).
        // SyncedPlayerList.SyncedPlayer.color(0): not translated, its class isn't translated (it uses Minecraft's `TextColor`).
        // SyncedPlayerList.SyncedPlayer.gender(0): not translated, its class isn't translated (it uses Minecraft's `TextColor`).
    }

    /// `WildfireButton` (com/wildfire/client/gui/WildfireButton.java)
    pub mod wildfire_button {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `Button`. Its static parts are below.
        // WildfireButton.WildfireButton(8): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.updateMessage(0): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.getBackgroundColor(0): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.drawInner(4): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.extractContents(4): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.setTransparent(1): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.setActive(1): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.setVisible(1): not translated, its class isn't translated (it extends Minecraft's `Button`).
        // WildfireButton.getTimeOpened(0): not translated, its class isn't translated (it extends Minecraft's `Button`).
    }

    /// `WildfireButton.Builder` (com/wildfire/client/gui/WildfireButton.java)
    pub mod wildfire_button_builder {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `Component`. Its static parts are below.
        // WildfireButton.Builder.message(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.position(2): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.size(2): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.onPress(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.narration(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.tooltip(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.active(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.active(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.renderer(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // WildfireButton.Builder.build(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
    }

    /// `WildfireButton.ButtonRenderer` (com/wildfire/client/gui/WildfireButton.java)
    pub mod wildfire_button_button_renderer {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // WildfireButton.ButtonRenderer.render(5): not translated, it has no body.
    }

    /// `WildfireButton.PressAction` (com/wildfire/client/gui/WildfireButton.java)
    pub mod wildfire_button_press_action {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // WildfireButton.PressAction.onPress(1): not translated, its class isn't translated (it's an interface).
        // WildfireButton.PressAction.onPress(1): not translated, its class isn't translated (it's an interface).
    }

    /// `WildfireSlider` (com/wildfire/client/gui/WildfireSlider.java)
    pub mod wildfire_slider {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `AbstractWidget`. Its static parts are below.
        // WildfireSlider.WildfireSlider(10): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.setArrowKeyStep(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.setMouseStep(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.updateMessage(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.applyValue(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.save(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.onRelease(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.onClick(2): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.keyPressed(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.onDrag(3): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.keyReleased(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.createNarrationMessage(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.extractWidgetRenderState(4): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.getFloatValue(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.getValue(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.setValue(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.setValueInternal(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.updateWidgetNarration(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.setValueFromMouse(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.setVisible(1): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
        // WildfireSlider.getTimeOpened(0): not translated, its class isn't translated (it extends Minecraft's `AbstractWidget`).
    }

    /// `WildfireSlider.Builder` (com/wildfire/client/gui/WildfireSlider.java)
    pub mod wildfire_slider_builder {
        use super::*;
        // The class itself isn't translated: it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats). Its static parts are below.
        // WildfireSlider.Builder.message(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.position(2): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.size(2): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.update(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.save(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.range(1): not translated, its body couldn't be read: expected `)` but found `(` (line 264).
        // WildfireSlider.Builder.range(2): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.current(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.forConfig(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.active(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.active(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.step(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.mouseStep(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
        // WildfireSlider.Builder.build(1): not translated, its class isn't translated (it uses `Float2ObjectFunction` (it.unimi.dsi.fastutil.floats)).
    }

    /// `WildfireToast` (com/wildfire/client/gui/WildfireToast.java)
    pub mod wildfire_toast {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `Toast`. Its static parts are below.
        pub static TEXTURE: LazyLock<JIdentifier> = LazyLock::new(|| JIdentifier::new("minecraft", "toast/advancement"));
        pub static ICON: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("bc_ribbon"));
        // WildfireToast.WildfireToast(3): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.getWantedVisibility(0): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.update(2): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.height(0): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.getTextHeight(0): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.extractRenderState(3): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.shouldHide(0): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.hide(0): not translated, its class isn't translated (it implements Minecraft's `Toast`).
        // WildfireToast.getTimeOpened(0): not translated, its class isn't translated (it implements Minecraft's `Toast`).
    }

    /// `BothBreastsPhysics` (com/wildfire/client/physics/BothBreastsPhysics.java)
    pub mod both_breasts_physics {
        use super::*;
        // The class itself isn't translated: it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`). Its static parts are below.
        // BothBreastsPhysics.BothBreastsPhysics(2): not translated, it stores a second reference to an object (Rust would need it copied or shared).
        // BothBreastsPhysics.BothBreastsPhysics(1): not translated, it uses EntityConfigHolder, which isn't translated (it's generic).
        // BothBreastsPhysics.tick(1): not translated, it uses Minecraft's `LivingEntity`.
        // BothBreastsPhysics.left(0): not translated, its class isn't translated (it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`)).
        // BothBreastsPhysics.right(0): not translated, its class isn't translated (it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`)).
    }

    /// `BreastPhysics` (com/wildfire/client/physics/BreastPhysics.java)
    pub mod breast_physics {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `Pose`. Its static parts are below.
        pub const TIGHTNESS_REDUCTION_FACTOR: f32 = 0.15f32;
        // BreastPhysics.BreastPhysics(1): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.vehicleSuppressesRotation(1): not translated, its body couldn't be read: expected `:` but found `var5` (line 58).
        // BreastPhysics.shouldUseVehicleYaw(2): not translated, it uses Minecraft's `LivingEntity`.
        // BreastPhysics.calcRotation(2): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.update(2): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.simplifiedTick(2): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.tickMovement(5): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.tickPose(2): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.tickVehicle(4): not translated, its body couldn't be read: expected `:` but found `boat` (line 193).
        // BreastPhysics.tickArmSwing(3): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.finishTick(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getPrePositionY(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getPositionY(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getPrePositionX(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getPositionX(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getBounceRotation(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getPreBounceRotation(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getBreastSize(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.getPreBreastSize(0): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        // BreastPhysics.clampMovement(1): not translated, its class isn't translated (it uses Minecraft's `Pose`).
        pub fn distance_from_median(p1: i32, p2: i32, mut point: f32) -> f32 {
            if p1 >= p2 {
                panic!("{}", "p2 must be greater than p1");
            }
            if (point < (p1 as f32)) || (point > (p2 as f32)) {
                panic!("{}", format!("{} is not within bounds of ({}, {})", j_float((point as f64)), p1, p2));
            }
            if (point != (p1 as f32)) && (point != (p2 as f32)) {
                let median: f32 = ((p2 - p1) as f32) / 2.0f32;
                point -= (p1 as f32);
                if point > median {
                    point = -(median - (point - median));
                }
                return point / median;
            } else {
                return 0.0f32;
            }
            #[allow(unreachable_code)]
            unreachable!()
        }
        // BreastPhysics.getSwingState(1): not translated, it uses Minecraft's `LivingEntity`.
    }

    /// `BreastPhysics.SwingState` (com/wildfire/client/physics/BreastPhysics.java)
    pub mod breast_physics_swing_state {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `HumanoidArm`. Its static parts are below.
        // BreastPhysics.SwingState.SwingState(6): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
        // BreastPhysics.SwingState.isSwinging(0): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
        // BreastPhysics.SwingState.tick(0): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
        // BreastPhysics.SwingState.duration(0): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
        // BreastPhysics.SwingState.arm(0): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
        // BreastPhysics.SwingState.amplifier(0): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
        // BreastPhysics.SwingState.xAmplifier(0): not translated, its class isn't translated (it uses Minecraft's `HumanoidArm`).
    }

    /// `BreastModel` (com/wildfire/client/render/BreastModel.java)
    pub mod breast_model {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `Model`. Its static parts are below.
        // DUMMY_PART: not translated, it uses Minecraft's `ModelPart`.
        // BreastModel.BreastModel(1): not translated, its class isn't translated (it extends Minecraft's `Model`).
        // BreastModel.renderToBuffer(5): not translated, its class isn't translated (it extends Minecraft's `Model`).
    }

    /// `BreastSide` (com/wildfire/client/render/BreastSide.java)
    pub mod breast_side {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // BreastSide.BreastSide(1): not translated, its class isn't translated (its constants carry values).
        // BreastSide.leftOrNegate(1): not translated, its class isn't translated (its constants carry values).
        // BreastSide.forSide(2): not translated, its class isn't translated (its constants carry values).
        // BreastSide.forSide(2): not translated, its class isn't translated (its constants carry values).
    }

    /// `DebugFactLine` (com/wildfire/client/render/debug/DebugFactLine.java)
    pub mod debug_fact_line {
        use super::*;
        // The class itself isn't translated: it implements `DebugLine`. Its static parts are below.
        // DebugFactLine.DebugFactLine(2): not translated, its class isn't translated (it implements `DebugLine`).
        // DebugFactLine.addToDisplay(2): not translated, its class isn't translated (it implements `DebugLine`).
        // DebugFactLine.name(0): not translated, its class isn't translated (it implements `DebugLine`).
        // DebugFactLine.fact(0): not translated, its class isn't translated (it implements `DebugLine`).
    }

    /// `DebugFactLine.Fact` (com/wildfire/client/render/debug/DebugFactLine.java)
    pub mod debug_fact_line_fact {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct Fact {
            pub value: String,
        }
        impl Fact {
            pub fn new() -> Self {
                let mut s = Self { value: String::new() };
                s
            }
            // DebugFactLine.Fact.text(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.text(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.formattedValue(2): not translated, it uses `Object`.
            // DebugFactLine.Fact.value(2): not translated, it uses Minecraft's `ChatFormatting`.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            // DebugFactLine.Fact.value(1): not translated, it's overloaded with the same number of parameters.
            pub fn result(&self) -> String {
                return self.value.to_string();
            }
        }
    }

    /// `DebugGroup` (com/wildfire/client/render/debug/DebugGroup.java)
    pub mod debug_group {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct DebugGroup {
            pub name: Option<String>,
            pub id: Option<JIdentifier>,
        }
        impl DebugGroup {
            // DebugGroup.DebugGroup(5): not translated, it uses Minecraft's `Component`.
            pub fn name(&self) -> Option<String> {
                return self.name.clone();
            }
            pub fn id(&self) -> Option<JIdentifier> {
                return self.id.clone();
            }
        }
        // DebugGroup.builder(0): not translated, it uses Builder, which isn't translated (it uses Minecraft's `Component`).
    }

    /// `DebugGroup.Builder` (com/wildfire/client/render/debug/DebugGroup.java)
    pub mod debug_group_builder {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `Component`. Its static parts are below.
        // LEGACY_PREFIX: not translated, it uses Minecraft's `ChatFormatting`.GRAY.
        // PREFIX: not translated, it uses Minecraft's `Component`.
        // DebugGroup.Builder.Builder(0): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // DebugGroup.Builder.id(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // DebugGroup.Builder.named(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // DebugGroup.Builder.preferredSide(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // DebugGroup.Builder.accentColor(1): not translated, its class isn't translated (it uses Minecraft's `Component`).
        // DebugGroup.Builder.build(0): not translated, its class isn't translated (it uses Minecraft's `Component`).
    }

    /// `DebugGroup.Side` (com/wildfire/client/render/debug/DebugGroup.java)
    pub mod debug_group_side {
        use super::*;
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
        pub enum Side {
            Left,
            Right,
        }
        impl Side {
            pub const VALUES: [Side; 2] = [Side::Left, Side::Right, ];
            /// Java's `name()`.
            pub fn java_name(self) -> &'static str {
                match self {
                    Side::Left => "LEFT",
                    Side::Right => "RIGHT",
                }
            }
            /// Java's `valueOf`: panics on a name that isn't one, as Java throws.
            pub fn value_of(name: &str) -> Self {
                match name {
                    "LEFT" => Side::Left,
                    "RIGHT" => Side::Right,
                    _ => panic!("No enum constant {name}"),
                }
            }
        }
    }

    /// `DebugLine` (com/wildfire/client/render/debug/DebugLine.java)
    pub mod debug_line {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // DebugLine.fact(2): not translated, it uses DebugLine, which isn't translated (it's an interface).
        // DebugLine.literal(1): not translated, it uses DebugLine, which isn't translated (it's an interface).
        // DebugLine.addToDisplay(2): not translated, it has no body.
    }

    /// `DebugLine.Literal` (com/wildfire/client/render/debug/DebugLine.java)
    pub mod debug_line_literal {
        use super::*;
        // The class itself isn't translated: it implements `DebugLine`. Its static parts are below.
        // DebugLine.Literal.Literal(1): not translated, its class isn't translated (it implements `DebugLine`).
        // DebugLine.Literal.addToDisplay(2): not translated, its class isn't translated (it implements `DebugLine`).
        // DebugLine.Literal.value(0): not translated, its class isn't translated (it implements `DebugLine`).
    }

    /// `DebugLines` (com/wildfire/client/render/debug/DebugLines.java)
    pub mod debug_lines {
        use super::*;
        // The class itself isn't translated: it uses DebugLine, which isn't translated (it's an interface). Its static parts are below.
        // DebugLines.DebugLines(1): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.DebugLines(0): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.addFirst(1): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.add(1): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.add(2): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.addAll(1): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.addHeader(1): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.fact(2): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.literal(1): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
        // DebugLines.submit(2): not translated, its class isn't translated (it uses DebugLine, which isn't translated (it's an interface)).
    }

    /// `GenderDebugHudEntry` (com/wildfire/client/render/debug/GenderDebugHudEntry.java)
    pub mod gender_debug_hud_entry {
        use super::*;
        // The class itself isn't translated: it implements `WildfireDebugEntry`. Its static parts are below.
        pub static SELF: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("self_gender_info"));
        pub static OTHER: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("target_gender_info"));
        // GenderDebugHudEntry.GenderDebugHudEntry(1): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
        // GenderDebugHudEntry.id(0): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
        // GenderDebugHudEntry.display(4): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
        // GenderDebugHudEntry.addEquippedChestplate(3): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
    }

    /// `PhysicsDebugHudEntry` (com/wildfire/client/render/debug/PhysicsDebugHudEntry.java)
    pub mod physics_debug_hud_entry {
        use super::*;
        // The class itself isn't translated: it implements `WildfireDebugEntry`. Its static parts are below.
        pub static ID: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("physics"));
        // GROUP: not translated, it calls DebugGroup.builder, which isn't translated.
        // PhysicsDebugHudEntry.id(0): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
        // PhysicsDebugHudEntry.display(4): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
        // PhysicsDebugHudEntry.add(3): not translated, its class isn't translated (it implements `WildfireDebugEntry`).
    }

    /// `WildfireDebugEntry` (com/wildfire/client/render/debug/WildfireDebugEntry.java)
    pub mod wildfire_debug_entry {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // WildfireDebugEntry.id(0): not translated, it has no body.
    }

    /// `GenderArmorLayer` (com/wildfire/client/render/GenderArmorLayer.java)
    pub mod gender_armor_layer {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // GenderArmorLayer.GenderArmorLayer(2): not translated, its class isn't translated (it's generic).
        // GenderArmorLayer.submit(6): not translated, its class isn't translated (it's generic).
        // GenderArmorLayer.isArmorStand(1): not translated, its class isn't translated (it's generic).
        // GenderArmorLayer.renderArmor(7): not translated, its class isn't translated (it's generic).
        // GenderArmorLayer.isLayerVisible(2): not translated, its class isn't translated (it's generic).
        // GenderArmorLayer.resizeBox(2): not translated, its class isn't translated (it's generic).
        // GenderArmorLayer.setupTransformations(5): not translated, its class isn't translated (it's generic).
    }

    /// `GenderLayer` (com/wildfire/client/render/GenderLayer.java)
    pub mod gender_layer {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // BREAST_SIDES: not translated, it uses BreastSide, which isn't translated (its constants carry values).
        // GenderLayer.GenderLayer(1): not translated, its class isn't translated (it's generic).
        // GenderLayer.submit(6): not translated, its class isn't translated (it's generic).
        // GenderLayer.setupRender(2): not translated, its class isn't translated (it's generic).
        // GenderLayer.isLayerVisible(2): not translated, its class isn't translated (it's generic).
        // GenderLayer.resizeBox(2): not translated, its class isn't translated (it's generic).
        // GenderLayer.setupTransformations(5): not translated, its class isn't translated (it's generic).
        // GenderLayer.renderBreast(7): not translated, its class isn't translated (it's generic).
        // GenderLayer.renderSides(8): not translated, its class isn't translated (it's generic).
    }

    /// `GenderLayer.BreastSideRenderer` (com/wildfire/client/render/GenderLayer.java)
    pub mod gender_layer_breast_side_renderer {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // GenderLayer.BreastSideRenderer.render(7): not translated, it has no body.
    }

    /// `GenderRenderState` (com/wildfire/client/render/GenderRenderState.java)
    pub mod gender_render_state {
        use super::*;
        // The class itself isn't translated: it uses Gender, which isn't translated (its constants carry values). Its static parts are below.
        // GenderRenderState.GenderRenderState(4): not translated, its class isn't translated (it uses Gender, which isn't translated (its constants carry values)).
    }

    /// `GenderRenderState.BreastPhysicsState` (com/wildfire/client/render/GenderRenderState.java)
    pub mod gender_render_state_breast_physics_state {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct BreastPhysicsState {
            pub pre_position_y: f32,
            pub position_y: f32,
            pub pre_position_x: f32,
            pub position_x: f32,
            pub pre_bounce_rotation: f32,
            pub bounce_rotation: f32,
            pub pre_breast_size: f32,
            pub breast_size: f32,
        }
        impl BreastPhysicsState {
            // GenderRenderState.BreastPhysicsState.BreastPhysicsState(1): not translated, it uses BreastPhysics, which isn't translated (it uses Minecraft's `Pose`).
            // GenderRenderState.BreastPhysicsState.getPositionY(0): not translated, unknown static GenderRenderState.this.
            // GenderRenderState.BreastPhysicsState.getPositionX(0): not translated, unknown static GenderRenderState.this.
            // GenderRenderState.BreastPhysicsState.getBounceRotation(0): not translated, unknown static GenderRenderState.this.
            // GenderRenderState.BreastPhysicsState.getBreastSize(0): not translated, unknown static GenderRenderState.this.
        }
    }

    /// `WildfireModelRenderer` (com/wildfire/client/render/WildfireModelRenderer.java)
    pub mod wildfire_model_renderer {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct WildfireModelRenderer {
        }
        impl WildfireModelRenderer {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // WildfireModelRenderer.renderBox(6): not translated, it uses Minecraft's `Pose`.
    }

    /// `WildfireModelRenderer.BreastModelBox` (com/wildfire/client/render/WildfireModelRenderer.java)
    pub mod wildfire_model_renderer_breast_model_box {
        use super::*;
        // The class itself isn't translated: it extends `ModelBox`. Its static parts are below.
        // WildfireModelRenderer.BreastModelBox.BreastModelBox(10): not translated, its class isn't translated (it extends `ModelBox`).
    }

    /// `WildfireModelRenderer.ModelBox` (com/wildfire/client/render/WildfireModelRenderer.java)
    pub mod wildfire_model_renderer_model_box {
        use super::*;
        // The class itself isn't translated: it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util)). Its static parts are below.
        // WildfireModelRenderer.ModelBox.ModelBox(11): not translated, its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))).
        // WildfireModelRenderer.ModelBox.initQuads(14): not translated, its class isn't translated (it uses UVLayout, which isn't translated (it uses `EnumMap` (java.util))).
    }

    /// `WildfireModelRenderer.OverlayModelBox` (com/wildfire/client/render/WildfireModelRenderer.java)
    pub mod wildfire_model_renderer_overlay_model_box {
        use super::*;
        // The class itself isn't translated: it extends `ModelBox`. Its static parts are below.
        // WildfireModelRenderer.OverlayModelBox.OverlayModelBox(10): not translated, its class isn't translated (it extends `ModelBox`).
    }

    /// `WildfireModelRenderer.PositionTextureVertex` (com/wildfire/client/render/WildfireModelRenderer.java)
    pub mod wildfire_model_renderer_position_texture_vertex {
        use super::*;
        #[derive(Clone, Debug, PartialEq)]
        pub struct PositionTextureVertex {
            pub x: f32,
            pub y: f32,
            pub z: f32,
            pub u: f32,
            pub v: f32,
        }
        impl PositionTextureVertex {
            pub fn new(x: f32, y: f32, z: f32, u: f32, v: f32) -> Self {
                let mut s = Self { x: x, y: y, z: z, u: u, v: v };
                s.x = x;
                s.y = y;
                s.z = z;
                s.u = u;
                s.v = v;
                s
            }
            pub fn with_texture_position(&self, tex_u: f32, tex_v: f32) -> wildfire_model_renderer_position_texture_vertex::PositionTextureVertex {
                return wildfire_model_renderer_position_texture_vertex::PositionTextureVertex::new(self.x, self.y, self.z, tex_u, tex_v);
            }
            pub fn x(&self) -> f32 {
                return self.x;
            }
            pub fn y(&self) -> f32 {
                return self.y;
            }
            pub fn z(&self) -> f32 {
                return self.z;
            }
            pub fn u(&self) -> f32 {
                return self.u;
            }
            pub fn v(&self) -> f32 {
                return self.v;
            }
        }
    }

    /// `WildfireModelRenderer.TexturedQuad` (com/wildfire/client/render/WildfireModelRenderer.java)
    pub mod wildfire_model_renderer_textured_quad {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct TexturedQuad {
            pub vertex_positions: Vec<wildfire_model_renderer_position_texture_vertex::PositionTextureVertex>,
            pub normal: JVec3,
            pub uvs: Vec<f32>,
        }
        impl TexturedQuad {
            // WildfireModelRenderer.TexturedQuad.TexturedQuad(8): not translated, it uses UVDirection, which isn't translated (its constants carry values).
        }
    }

    /// `GenderArmorResourceManager` (com/wildfire/client/resources/GenderArmorResourceManager.java)
    pub mod gender_armor_resource_manager {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `SimpleJsonResourceReloadListener`. Its static parts are below.
        pub static ID: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("armor_data"));
        // INSTANCE: not translated, it uses GenderArmorResourceManager, which isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`).
        // LEGACY: not translated, it uses GenderArmorResourceManager, which isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`).
        // GenderArmorResourceManager.GenderArmorResourceManager(0): not translated, its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`).
        // GenderArmorResourceManager.GenderArmorResourceManager(2): not translated, its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`).
        // GenderArmorResourceManager.prepare(2): not translated, its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`).
        // GenderArmorResourceManager.apply(3): not translated, its class isn't translated (it extends Minecraft's `SimpleJsonResourceReloadListener`).
        // GenderArmorResourceManager.get(1): not translated, it uses IGenderArmor, which isn't translated (it's an interface).
        // GenderArmorResourceManager.get(1): not translated, it uses IGenderArmor, which isn't translated (it's an interface).
    }

    /// `WildfireClientEventHandler` (com/wildfire/client/WildfireClientEventHandler.java)
    pub mod wildfire_client_event_handler {
        use super::*;
        pub static TIMER: JCell<i32> = JCell::new(0);
        #[derive(Clone, Debug)]
        pub struct WildfireClientEventHandler {
        }
        impl WildfireClientEventHandler {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // WildfireClientEventHandler.onPlayerNametag(4): not translated, it uses Minecraft's `AvatarRenderState`.
        // WildfireClientEventHandler.renderTooltip(3): not translated, it uses Minecraft's `ItemStack`.
        // WildfireClientEventHandler.renderHud(2): not translated, it uses Minecraft's `GuiGraphicsExtractor`.
        // WildfireClientEventHandler.onEntityUnload(2): not translated, it uses Minecraft's `Entity`.
        // WildfireClientEventHandler.onClientTick(1): not translated, it uses Minecraft's `Minecraft`.
        // WildfireClientEventHandler.clientDisconnect(0): not translated, it calls WildfireClientAPI.players, which isn't translated.
        // WildfireClientEventHandler.clientJoin(1): not translated, it uses Minecraft's `Minecraft`.
        // WildfireClientEventHandler.onEntityTick(1): not translated, it uses Minecraft's `LivingEntity`.
        // WildfireClientEventHandler.addAvatarRenderLayers(3): not translated, it uses Minecraft's `AvatarRenderer`.
        // WildfireClientEventHandler.addArmorStandRenderLayers(3): not translated, it uses Minecraft's `ArmorStandRenderer`.
    }

    /// `WildfireClientHelper` (com/wildfire/client/WildfireClientHelper.java)
    pub mod wildfire_client_helper {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct WildfireClientHelper {
        }
        impl WildfireClientHelper {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // WildfireClientHelper.getArmorConfig(1): not translated, it uses IGenderArmor, which isn't translated (it's an interface).
    }

    /// `WildfireGenderClient` (com/wildfire/client/WildfireGenderClient.java)
    pub mod wildfire_gender_client {
        use super::*;
        // LOAD_EXECUTOR: not translated, it calls Minecraft's `Util`.ioPool.
        #[derive(Clone, Debug)]
        pub struct WildfireGenderClient {
        }
        impl WildfireGenderClient {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // WildfireGenderClient.tryMigrate(0): not translated, it calls WildfireGenderClient.tryMigrate, which isn't translated.
        // WildfireGenderClient.tryMigrate(2): not translated, unknown static LoaderAgnostics.INSTANCE.
        // WildfireGenderClient.loadGenderInfo(3): not translated, it uses PlayerConfigHolder, which isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // WildfireGenderClient.loadGenderInfo(3): not translated, it uses PlayerConfigHolder, which isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // WildfireGenderClient.getNametag(1): not translated, it uses Minecraft's `Component`.
    }

    /// `WildfireKeyBindings` (com/wildfire/client/WildfireKeyBindings.java)
    pub mod wildfire_key_bindings {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // WildfireKeyBindings.createConfigKeyBind(1): not translated, it uses Minecraft's `KeyMapping`.
        // WildfireKeyBindings.createToggleKeybind(1): not translated, it uses Minecraft's `KeyMapping`.
        // WildfireKeyBindings.category(0): not translated, it has no body.
        // WildfireKeyBindings.configKey(0): not translated, it has no body.
        // WildfireKeyBindings.toggleKey(0): not translated, it has no body.
    }

    /// `AbstractWildfireCommand` (com/wildfire/common/command/AbstractWildfireCommand.java)
    pub mod abstract_wildfire_command {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // AbstractWildfireCommand.AbstractWildfireCommand(1): not translated, its class isn't translated (it's generic).
        // AbstractWildfireCommand.send(2): not translated, its class isn't translated (it's generic).
        // AbstractWildfireCommand.getOrDefault(4): not translated, it's generic.
        // AbstractWildfireCommand.sendHelp(3): not translated, its class isn't translated (it's generic).
        // AbstractWildfireCommand.boundedFloat(1): not translated, its body couldn't be read: expected `)` but found `(` (line 63).
        // AbstractWildfireCommand.boolArgumentType(0): not translated, it uses Minecraft's `ArgumentType`.
        // AbstractWildfireCommand.stringEnumArgument(1): not translated, it's generic.
    }

    /// `CommandHelper` (com/wildfire/common/command/CommandHelper.java)
    pub mod command_helper {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // CommandHelper.literal(1): not translated, it has no body.
        // CommandHelper.argument(2): not translated, it has no body.
        // CommandHelper.getPlayer(1): not translated, it has no body.
        // CommandHelper.sendSystemMessage(2): not translated, it has no body.
        // CommandHelper.sendFailure(2): not translated, it has no body.
    }

    /// `GenderSuggestionProvider` (com/wildfire/common/command/mannequins/GenderSuggestionProvider.java)
    pub mod gender_suggestion_provider {
        use super::*;
        // INSTANCE: not translated, it uses Minecraft's `SuggestionProvider`.
        #[derive(Clone, Debug)]
        pub struct GenderSuggestionProvider {
        }
        impl GenderSuggestionProvider {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // GenderSuggestionProvider.getSuggestionProvider(0): not translated, it uses Minecraft's `SuggestionProvider`.
        // GenderSuggestionProvider.names(0): not translated, it uses `Stream` (java.util.stream).
    }

    /// `MannequinCommands` (com/wildfire/common/command/mannequins/MannequinCommands.java)
    pub mod mannequin_commands {
        use super::*;
        // The class itself isn't translated: it extends `AbstractWildfireCommand` (com.wildfire.common.command). Its static parts are below.
        // NOT_A_MANNEQUIN: not translated, it uses Minecraft's `SimpleCommandExceptionType`.
        // TARGET_NOT_AVATAR: not translated, it uses Minecraft's `SimpleCommandExceptionType`.
        // MannequinCommands.MannequinCommands(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)).
        // MannequinCommands.createNode(0): not translated, its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)).
        // MannequinCommands.getMannequin(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)).
        // MannequinCommands.getCopyTarget(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)).
        // MannequinCommands.editMannequin(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)).
        // MannequinCommands.copyAllOntoMannequin(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand` (com.wildfire.common.command)).
        // MannequinCommands.copy(3): not translated, it's generic.
        // MannequinCommands.setter(2): not translated, it's generic.
    }

    /// `MannequinComponent` (com/wildfire/common/command/mannequins/MannequinComponent.java)
    pub mod mannequin_component {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // MannequinComponent.MannequinComponent(5): not translated, its class isn't translated (it's generic).
        // MannequinComponent.builder(0): not translated, it's generic.
        // MannequinComponent.builder(1): not translated, it's generic.
        // MannequinComponent.name(0): not translated, its class isn't translated (it's generic).
        // MannequinComponent.rawValue(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.formattedValue(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.argument(2): not translated, its class isn't translated (it's generic).
        // MannequinComponent.update(3): not translated, its class isn't translated (it's generic).
        // MannequinComponent.update(2): not translated, its class isn't translated (it's generic).
    }

    /// `MannequinComponent.Builder` (com/wildfire/common/command/mannequins/MannequinComponent.java)
    pub mod mannequin_component_builder {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // MannequinComponent.Builder.argument(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.name(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.name(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.getter(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.parser(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.parser(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.suggests(1): not translated, its class isn't translated (it's generic).
        // MannequinComponent.Builder.build(0): not translated, its class isn't translated (it's generic).
    }

    /// `MannequinComponent.ConfigValueGetter` (com/wildfire/common/command/mannequins/MannequinComponent.java)
    pub mod mannequin_component_config_value_getter {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // MannequinComponent.ConfigValueGetter.get(1): not translated, it has no body.
    }

    /// `MannequinComponent.Parser` (com/wildfire/common/command/mannequins/MannequinComponent.java)
    pub mod mannequin_component_parser {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // MannequinComponent.Parser.of(1): not translated, it's generic.
        // MannequinComponent.Parser.parse(2): not translated, it has no body.
    }

    /// `MannequinComponents` (com/wildfire/common/command/mannequins/MannequinComponents.java)
    pub mod mannequin_components {
        use super::*;
        // INVALID_GENDER_INPUT: not translated, it uses Minecraft's `DynamicCommandExceptionType`.
        // components: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // GENDER: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // BREAST_SIZE: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // BREAST_OFFSET_X: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // BREAST_OFFSET_Y: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // BREAST_OFFSET_Z: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // BREAST_CLEAVAGE: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // SHOW_IN_ARMOR: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // PHYSICS: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // PHYSICS_BOUNCE: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // PHYSICS_FLOPPY: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // PHYSICS_UNIBOOB: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // HURT_SOUNDS: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        // VOICE_PITCH: not translated, it uses MannequinComponent, which isn't translated (it's generic).
        #[derive(Clone, Debug)]
        pub struct MannequinComponents {
        }
        impl MannequinComponents {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // MannequinComponents.register(1): not translated, it's generic.
        // MannequinComponents.components(0): not translated, it uses MannequinComponent, which isn't translated (it's generic).
    }

    /// `ServerCommandHelper` (com/wildfire/common/command/ServerCommandHelper.java)
    pub mod server_command_helper {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ServerCommandHelper.getPlayer(1): not translated, it has no body.
        // ServerCommandHelper.requirePermissions(1): not translated, its class isn't translated (it's an interface).
    }

    /// `ServerCommandHelper.CommandPermission` (com/wildfire/common/command/ServerCommandHelper.java)
    pub mod server_command_helper_command_permission {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `Permission`. Its static parts are below.
        // ServerCommandHelper.CommandPermission.CommandPermission(2): not translated, its class isn't translated (it uses Minecraft's `Permission`).
        // ServerCommandHelper.CommandPermission.key(0): not translated, its class isn't translated (it uses Minecraft's `Permission`).
        // ServerCommandHelper.CommandPermission.vanilla(0): not translated, its class isn't translated (it uses Minecraft's `Permission`).
    }

    /// `WildfireServerCommand` (com/wildfire/common/command/WildfireServerCommand.java)
    pub mod wildfire_server_command {
        use super::*;
        // The class itself isn't translated: it extends `AbstractWildfireCommand`. Its static parts are below.
        // WildfireServerCommand.WildfireServerCommand(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand`).
        // WildfireServerCommand.register(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand`).
        // WildfireServerCommand.createDebugNode(0): not translated, its class isn't translated (it extends `AbstractWildfireCommand`).
        // WildfireServerCommand.syncStats(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand`).
        // WildfireServerCommand.equipTrimmedChestplate(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand`).
        // WildfireServerCommand.spawnArmorStand(1): not translated, its class isn't translated (it extends `AbstractWildfireCommand`).
    }

    /// `ConfigTranslation` (com/wildfire/common/config/ConfigTranslation.java)
    pub mod config_translation {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ConfigTranslation.getTranslationKey(0): not translated, it has no body.
        // ConfigTranslation.title(0): not translated, it has no body.
        // ConfigTranslation.tooltip(0): not translated, it has no body.
        // ConfigTranslation.button(0): not translated, its class isn't translated (it's an interface).
        pub fn get_section_title(title: &str, is_section: bool) -> Option<String> {
            return if is_section { Some(format!("Edit {}", title)) } else { None };
        }
    }

    /// `Configuration` (com/wildfire/common/config/Configuration.java)
    pub mod configuration {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        pub const CONFIG_DIR: &str = "FemaleGenderMod";
        // Configuration.Configuration(2): not translated, its class isn't translated (it's generic).
        // Configuration.Configuration(3): not translated, its class isn't translated (it's generic).
        // Configuration.supportsSaving(0): not translated, unknown static LoaderAgnostics.INSTANCE.
        // Configuration.exists(0): not translated, its class isn't translated (it's generic).
        // Configuration.save(1): not translated, its class isn't translated (it's generic).
        // Configuration.load(0): not translated, its class isn't translated (it's generic).
        // Configuration.read(0): not translated, its class isn't translated (it's generic).
    }

    /// `ShowPlayerListMode` (com/wildfire/common/config/enums/ShowPlayerListMode.java)
    pub mod show_player_list_mode {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // BY_ID: not translated, it uses ShowPlayerListMode, which isn't translated (its constants carry values).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // CODEC_OR_LEGACY: not translated, it uses Minecraft's `Codec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ShowPlayerListMode.ShowPlayerListMode(2): not translated, its class isn't translated (its constants carry values).
        // ShowPlayerListMode.getSerializedName(0): not translated, its class isn't translated (its constants carry values).
        // ShowPlayerListMode.next(0): not translated, its class isn't translated (its constants carry values).
        // ShowPlayerListMode.isVisible(0): not translated, its class isn't translated (its constants carry values).
        // ShowPlayerListMode.tooltip(0): not translated, its class isn't translated (its constants carry values).
        // ShowPlayerListMode.getTranslatedName(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `SyncVerbosity` (com/wildfire/common/config/enums/SyncVerbosity.java)
    pub mod sync_verbosity {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // BY_ID: not translated, it uses SyncVerbosity, which isn't translated (its constants carry values).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // CODEC_OR_LEGACY: not translated, it uses Minecraft's `Codec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // SyncVerbosity.SyncVerbosity(1): not translated, its class isn't translated (its constants carry values).
        // SyncVerbosity.getSerializedName(0): not translated, its class isn't translated (its constants carry values).
        // SyncVerbosity.getTranslatedName(0): not translated, its class isn't translated (its constants carry values).
        // SyncVerbosity.argumentType(0): not translated, it uses Minecraft's `ArgumentType`.
    }

    /// `SyncVerbosity.SyncVerbosityArgumentType` (com/wildfire/common/config/enums/SyncVerbosity.java)
    pub mod sync_verbosity_sync_verbosity_argument_type {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `StringRepresentableArgument`. Its static parts are below.
        // INSTANCE: not translated, it uses SyncVerbosityArgumentType, which isn't translated (it extends Minecraft's `StringRepresentableArgument`).
        // SyncVerbosity.SyncVerbosityArgumentType.SyncVerbosityArgumentType(0): not translated, its class isn't translated (it extends Minecraft's `StringRepresentableArgument`).
    }

    /// `GenderConfigTranslations` (com/wildfire/common/config/GenderConfigTranslations.java)
    pub mod gender_config_translations {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // GenderConfigTranslations.GenderConfigTranslations(3): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.GenderConfigTranslations(4): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.GenderConfigTranslations(4): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.getTranslationKey(0): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.title(0): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.tooltip(0): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.button(0): not translated, its class isn't translated (its constants carry values).
        // GenderConfigTranslations.tooltipComponent(0): not translated, its class isn't translated (its constants carry values).
    }

    /// `UVs` (com/wildfire/common/config/UVs.java)
    pub mod u_vs {
        use super::*;
        // The class itself isn't translated: it implements `Iterable`. Its static parts are below.
        // LEFT_BREAST_UV_LAYOUT: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // RIGHT_BREAST_UV_LAYOUT: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // LEFT_BREAST_OVERLAY_UV_LAYOUT: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // RIGHT_BREAST_OVERLAY_UV_LAYOUT: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // LEGACY_CODEC: not translated, it uses Minecraft's `MapCodec`.
        // CODEC_OR_LEGACY: not translated, it uses Minecraft's `MapCodec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // UVs.UVs(2): not translated, its class isn't translated (it implements `Iterable`).
        // UVs.createConfigKey(1): not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // UVs.iterator(0): not translated, its class isn't translated (it implements `Iterable`).
        // UVs.reset(0): not translated, its class isn't translated (it implements `Iterable`).
        // UVs.skin(0): not translated, its class isn't translated (it implements `Iterable`).
        // UVs.overlay(0): not translated, its class isn't translated (it implements `Iterable`).
    }

    /// `UVs.Layer` (com/wildfire/common/config/UVs.java)
    pub mod u_vs_layer {
        use super::*;
        // The class itself isn't translated: it uses ConfigValue, which isn't translated (it's an interface). Its static parts are below.
        // UVs.Layer.Layer(2): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // UVs.Layer.codec(2): not translated, it uses Minecraft's `Codec`.
        // UVs.Layer.legacyCodec(4): not translated, it uses Minecraft's `MapCodec`.
        // UVs.Layer.streamCodec(2): not translated, it uses Minecraft's `StreamCodec`.
        // UVs.Layer.reset(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // UVs.Layer.left(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // UVs.Layer.right(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
    }

    /// `UVs.LayoutIterator` (com/wildfire/common/config/UVs.java)
    pub mod u_vs_layout_iterator {
        use super::*;
        // The class itself isn't translated: it implements `Iterator` (java.util). Its static parts are below.
        // UVs.LayoutIterator.hasNext(0): not translated, its class isn't translated (it implements `Iterator` (java.util)).
        // UVs.LayoutIterator.next(0): not translated, its class isn't translated (it implements `Iterator` (java.util)).
    }

    /// `ConfigRange` (com/wildfire/common/config/validator/ConfigRange.java)
    pub mod config_range {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // ConfigRange.ConfigRange(2): not translated, its class isn't translated (it's generic).
        // ConfigRange.validate(1): not translated, its class isn't translated (it's generic).
        // ConfigRange.codecValidation(1): not translated, its class isn't translated (it's generic).
        // ConfigRange.minInclusive(0): not translated, its class isn't translated (it's generic).
        // ConfigRange.maxInclusive(0): not translated, its class isn't translated (it's generic).
    }

    /// `ConfigValidator` (com/wildfire/common/config/validator/ConfigValidator.java)
    pub mod config_validator {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ConfigValidator.validate(1): not translated, it has no body.
        // ConfigValidator.codecValidation(1): not translated, it has no body.
        // ConfigValidator.hasCodecValidation(0): not translated, its class isn't translated (it's an interface).
    }

    /// `ConfigValue` (com/wildfire/common/config/value/ConfigValue.java)
    pub mod config_value {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // ConfigValue.validator(0): not translated, it has no body.
        // ConfigValue.reset(0): not translated, it has no body.
        // ConfigValue.update(1): not translated, its class isn't translated (it's an interface).
        // ConfigValue.update(1): not translated, its class isn't translated (it's an interface).
        // ConfigValue.accept(1): not translated, its class isn't translated (it's an interface).
    }

    /// `KeyBackedConfigValue` (com/wildfire/common/config/value/KeyBackedConfigValue.java)
    pub mod key_backed_config_value {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // KeyBackedConfigValue.KeyBackedConfigValue(2): not translated, its body couldn't be read: an assert.
        // KeyBackedConfigValue.validator(0): not translated, its class isn't translated (it's generic).
        // KeyBackedConfigValue.get(0): not translated, its class isn't translated (it's generic).
        // KeyBackedConfigValue.reset(0): not translated, its class isn't translated (it's generic).
        // KeyBackedConfigValue.update(1): not translated, its class isn't translated (it's generic).
        // KeyBackedConfigValue.toString(0): not translated, its class isn't translated (it's generic).
    }

    /// `ArmorStandConfig` (com/wildfire/common/entities/armorstands/ArmorStandConfig.java)
    pub mod armor_stand_config {
        use super::*;
        // The class itself isn't translated: it extends `EntityConfig` (com.wildfire.common.entities). Its static parts are below.
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // ArmorStandConfig.ArmorStandConfig(3): not translated, its class isn't translated (it extends `EntityConfig` (com.wildfire.common.entities)).
        // ArmorStandConfig.createDefault(0): not translated, it uses ArmorStandConfig, which isn't translated (it extends `EntityConfig` (com.wildfire.common.entities)).
    }

    /// `ArmorStandConfigHolder` (com/wildfire/common/entities/armorstands/ArmorStandConfigHolder.java)
    pub mod armor_stand_config_holder {
        use super::*;
        // The class itself isn't translated: it extends `EntityConfigHolder` (com.wildfire.common.entities). Its static parts are below.
        // ArmorStandConfigHolder.ArmorStandConfigHolder(1): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // ArmorStandConfigHolder.readFromStack(1): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // ArmorStandConfigHolder.hasJacketLayer(0): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
    }

    /// `AbstractAvatarConfigHolder` (com/wildfire/common/entities/avatars/AbstractAvatarConfigHolder.java)
    pub mod abstract_avatar_config_holder {
        use super::*;
        // The class itself isn't translated: it extends `EntityConfigHolder` (com.wildfire.common.entities). Its static parts are below.
        // AbstractAvatarConfigHolder.AbstractAvatarConfigHolder(2): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // AbstractAvatarConfigHolder.updateFromJson(1): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // AbstractAvatarConfigHolder.updateFromPacket(1): not translated, it has no body.
        // AbstractAvatarConfigHolder.tryPlayHurtSound(1): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // AbstractAvatarConfigHolder.getDebugInfo(0): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // AbstractAvatarConfigHolder.sounds(0): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
        // AbstractAvatarConfigHolder.showBreastsInArmor(0): not translated, its class isn't translated (it extends `EntityConfigHolder` (com.wildfire.common.entities)).
    }

    /// `MannequinConfigHolder` (com/wildfire/common/entities/avatars/MannequinConfigHolder.java)
    pub mod mannequin_config_holder {
        use super::*;
        // The class itself isn't translated: it extends `AbstractAvatarConfigHolder`. Its static parts are below.
        // MannequinConfigHolder.MannequinConfigHolder(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder`).
        // MannequinConfigHolder.updateFromPacket(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder`).
        // MannequinConfigHolder.canEdit(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder`).
        // MannequinConfigHolder.setConfig(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder`).
        // MannequinConfigHolder.sync(2): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder`).
        // MannequinConfigHolder.setConfigAndSync(3): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder`).
    }

    /// `BreastDataComponent` (com/wildfire/common/entities/BreastDataComponent.java)
    pub mod breast_data_component {
        use super::*;
        // The class itself isn't translated: it uses Minecraft's `CustomData`. Its static parts are below.
        pub const LEGACY_KEY: &str = "WildfireGender";
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // LEGACY_CODEC: not translated, it uses Minecraft's `Codec`.
        // OR_LEGACY: not translated, it uses Minecraft's `Codec`.
        // BreastDataComponent.BreastDataComponent(5): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.legacy(2): not translated, its body couldn't be read: expected `)` but found `(` (line 44).
        // BreastDataComponent.fromPlayer(2): not translated, it uses BreastDataComponent, which isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.fromComponent(1): not translated, it uses BreastDataComponent, which isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.write(1): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.writeToStack(2): not translated, it uses Minecraft's `Player`.
        // BreastDataComponent.removeFromStack(1): needs the game, so it's in game_side.rs.
        // BreastDataComponent.withComponent(1): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.breastSize(0): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.cleavage(0): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.offsets(0): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.jacket(0): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
        // BreastDataComponent.nbtComponent(0): not translated, its class isn't translated (it uses Minecraft's `CustomData`).
    }

    /// `BreastState` (com/wildfire/common/entities/BreastState.java)
    pub mod breast_state {
        use super::*;
        // CODEC: not translated, it uses Minecraft's `Codec`.
        #[derive(Clone, Debug)]
        pub struct BreastState {
            pub breast_size: f32,
            pub cleavage: f32,
            pub offsets: Option<JVec3>,
        }
        impl BreastState {
            pub fn new_3(breast_size: f32, cleavage: f32, offsets: JVec3) -> Self {
                let mut s = Self { breast_size: breast_size, cleavage: cleavage, offsets: Some(offsets) };
                s.breast_size = breast_size;
                s.cleavage = cleavage;
                s.offsets = Some(offsets);
                s
            }
            // BreastState.BreastState(1): not translated, its constructors are overloaded with the same number of parameters.
            // BreastState.BreastState(1): not translated, its constructors are overloaded with the same number of parameters.
            pub fn breast_size(&self) -> f32 {
                return self.breast_size;
            }
            pub fn cleavage(&self) -> f32 {
                return self.cleavage;
            }
            pub fn offsets(&self) -> Option<JVec3> {
                return self.offsets.clone();
            }
        }
    }

    /// `EntityConfig` (com/wildfire/common/entities/EntityConfig.java)
    pub mod entity_config {
        use super::*;
        // The class itself isn't translated: it uses ConfigValue, which isn't translated (it's an interface). Its static parts are below.
        // GENDER: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // EntityConfig.codecGroup(1): not translated, it's generic.
        // EntityConfig.EntityConfig(3): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
    }

    /// `EntityConfigHolder` (com/wildfire/common/entities/EntityConfigHolder.java)
    pub mod entity_config_holder {
        use super::*;
        // The class itself isn't translated: it's generic. Its static parts are below.
        // EntityConfigHolder.EntityConfigHolder(2): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.config(0): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.breastPhysics(0): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.getDebugInfo(0): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.toString(0): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.gender(0): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.breasts(0): not translated, its class isn't translated (it's generic).
        // EntityConfigHolder.uvs(0): not translated, its class isn't translated (it's generic).
    }

    /// `PlayerConfigHolder` (com/wildfire/common/entities/players/PlayerConfigHolder.java)
    pub mod player_config_holder {
        use super::*;
        // The class itself isn't translated: it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars). Its static parts are below.
        // PlayerConfigHolder.PlayerConfigHolder(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.getSyncStatus(0): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.attemptCloudSync(0): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.hasLocalConfig(0): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.loadFromDisk(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.save(0): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.toJson(0): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.updateFromJson(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.updateFromPacket(1): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
        // PlayerConfigHolder.getDebugInfo(0): not translated, its class isn't translated (it extends `AbstractAvatarConfigHolder` (com.wildfire.common.entities.avatars)).
    }

    /// `SyncStatus` (com/wildfire/common/entities/players/SyncStatus.java)
    pub mod sync_status {
        use super::*;
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
        pub enum SyncStatus {
            Cached,
            Synced,
            Unknown,
        }
        impl SyncStatus {
            pub const VALUES: [SyncStatus; 3] = [SyncStatus::Cached, SyncStatus::Synced, SyncStatus::Unknown, ];
            /// Java's `name()`.
            pub fn java_name(self) -> &'static str {
                match self {
                    SyncStatus::Cached => "CACHED",
                    SyncStatus::Synced => "SYNCED",
                    SyncStatus::Unknown => "UNKNOWN",
                }
            }
            /// Java's `valueOf`: panics on a name that isn't one, as Java throws.
            pub fn value_of(name: &str) -> Self {
                match name {
                    "CACHED" => SyncStatus::Cached,
                    "SYNCED" => SyncStatus::Synced,
                    "UNKNOWN" => SyncStatus::Unknown,
                    _ => panic!("No enum constant {name}"),
                }
            }
        }
    }

    /// `Sounds` (com/wildfire/common/entities/Sounds.java)
    pub mod sounds {
        use super::*;
        // The class itself isn't translated: it uses ConfigValue, which isn't translated (it's an interface). Its static parts are below.
        // HURT_SOUNDS: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // VOICE_PITCH: not translated, it uses `ConfigKey` (com.wildfire.common.config.value).
        // CODEC: not translated, it uses Minecraft's `Codec`.
        // LEGACY_CODEC: not translated, it uses Minecraft's `MapCodec`.
        // CODEC_OR_LEGACY: not translated, it uses Minecraft's `MapCodec`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // Sounds.Sounds(2): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // Sounds.hurt(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
        // Sounds.voicePitch(0): not translated, its class isn't translated (it uses ConfigValue, which isn't translated (it's an interface)).
    }

    /// `LoaderAgnostics` (com/wildfire/common/LoaderAgnostics.java)
    pub mod loader_agnostics {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // LoaderAgnostics.name(0): not translated, it has no body.
        // LoaderAgnostics.getLoaderVersion(0): not translated, it has no body.
        // LoaderAgnostics.getConfigDir(0): not translated, it has no body.
        // LoaderAgnostics.isDevelopmentEnv(0): not translated, it has no body.
        // LoaderAgnostics.getModVersion(1): not translated, it has no body.
        // LoaderAgnostics.onClient(0): not translated, it has no body.
        // LoaderAgnostics.readFromMannequin(1): not translated, it has no body.
        // LoaderAgnostics.writeToMannequin(2): not translated, it has no body.
    }

    /// `AbstractHelloConfigurationTask` (com/wildfire/common/networking/packets/hello/AbstractHelloConfigurationTask.java)
    pub mod abstract_hello_configuration_task {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `ConfigurationTask`. Its static parts are below.
        pub static ID: LazyLock<JIdentifier> = LazyLock::new(|| wildfire_gender::id("hello"));
        // TYPE: not translated, it uses Minecraft's `Type`.
        // AbstractHelloConfigurationTask.createPacket(0): not translated, its class isn't translated (it implements Minecraft's `ConfigurationTask`).
        // AbstractHelloConfigurationTask.type(0): not translated, its class isn't translated (it implements Minecraft's `ConfigurationTask`).
    }

    /// `ClientboundSyncHelloPacket` (com/wildfire/common/networking/packets/hello/ClientboundSyncHelloPacket.java)
    pub mod clientbound_sync_hello_packet {
        use super::*;
        // The class itself isn't translated: it implements `SyncHelloPacket`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ClientboundSyncHelloPacket.ClientboundSyncHelloPacket(1): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ClientboundSyncHelloPacket.ClientboundSyncHelloPacket(0): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ClientboundSyncHelloPacket.type(0): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ClientboundSyncHelloPacket.handle(2): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ClientboundSyncHelloPacket.version(0): not translated, its class isn't translated (it implements `SyncHelloPacket`).
    }

    /// `ServerboundSyncHelloPacket` (com/wildfire/common/networking/packets/hello/ServerboundSyncHelloPacket.java)
    pub mod serverbound_sync_hello_packet {
        use super::*;
        // The class itself isn't translated: it implements `SyncHelloPacket`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ServerboundSyncHelloPacket.ServerboundSyncHelloPacket(1): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ServerboundSyncHelloPacket.ServerboundSyncHelloPacket(0): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ServerboundSyncHelloPacket.type(0): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ServerboundSyncHelloPacket.handle(1): not translated, its class isn't translated (it implements `SyncHelloPacket`).
        // ServerboundSyncHelloPacket.version(0): not translated, its class isn't translated (it implements `SyncHelloPacket`).
    }

    /// `SyncHelloPacket` (com/wildfire/common/networking/packets/hello/SyncHelloPacket.java)
    pub mod sync_hello_packet {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
    }

    /// `ClientboundEditMannequinPacket` (com/wildfire/common/networking/packets/mannequins/ClientboundEditMannequinPacket.java)
    pub mod clientbound_edit_mannequin_packet {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `CustomPacketPayload`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ClientboundEditMannequinPacket.ClientboundEditMannequinPacket(2): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundEditMannequinPacket.ClientboundEditMannequinPacket(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundEditMannequinPacket.type(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundEditMannequinPacket.handle(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundEditMannequinPacket.uuid(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundEditMannequinPacket.config(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
    }

    /// `ClientboundMannequinDataPacket` (com/wildfire/common/networking/packets/mannequins/ClientboundMannequinDataPacket.java)
    pub mod clientbound_mannequin_data_packet {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `CustomPacketPayload`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ClientboundMannequinDataPacket.ClientboundMannequinDataPacket(2): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundMannequinDataPacket.ClientboundMannequinDataPacket(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundMannequinDataPacket.type(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundMannequinDataPacket.handle(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundMannequinDataPacket.uuid(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundMannequinDataPacket.config(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
    }

    /// `ServerboundMannequinDataPacket` (com/wildfire/common/networking/packets/mannequins/ServerboundMannequinDataPacket.java)
    pub mod serverbound_mannequin_data_packet {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `CustomPacketPayload`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ServerboundMannequinDataPacket.ServerboundMannequinDataPacket(2): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundMannequinDataPacket.ServerboundMannequinDataPacket(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundMannequinDataPacket.type(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundMannequinDataPacket.handle(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundMannequinDataPacket.uuid(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundMannequinDataPacket.config(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
    }

    /// `ClientboundSyncPacket` (com/wildfire/common/networking/packets/sync/ClientboundSyncPacket.java)
    pub mod clientbound_sync_packet {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `CustomPacketPayload`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ClientboundSyncPacket.ClientboundSyncPacket(2): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundSyncPacket.ClientboundSyncPacket(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundSyncPacket.type(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundSyncPacket.handle(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundSyncPacket.uuid(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ClientboundSyncPacket.config(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
    }

    /// `ServerboundSyncPacket` (com/wildfire/common/networking/packets/sync/ServerboundSyncPacket.java)
    pub mod serverbound_sync_packet {
        use super::*;
        // The class itself isn't translated: it implements Minecraft's `CustomPacketPayload`. Its static parts are below.
        // TYPE: not translated, it uses Minecraft's `Type`.
        // STREAM_CODEC: not translated, it uses Minecraft's `StreamCodec`.
        // ServerboundSyncPacket.ServerboundSyncPacket(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundSyncPacket.type(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundSyncPacket.handle(1): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
        // ServerboundSyncPacket.config(0): not translated, its class isn't translated (it implements Minecraft's `CustomPacketPayload`).
    }

    /// `WildfireNetworking` (com/wildfire/common/networking/WildfireNetworking.java)
    pub mod wildfire_networking {
        use super::*;
        // The class itself isn't translated: it's an interface. Its static parts are below.
        // WildfireNetworking.canSendToPlayer(2): not translated, it has no body.
        // WildfireNetworking.canSendToServer(2): not translated, it has no body.
        // WildfireNetworking.versionMatches(1): not translated, it has no body.
        // WildfireNetworking.sendToClient(2): not translated, it has no body.
        // WildfireNetworking.sendToServer(1): not translated, it has no body.
        // WildfireNetworking.playersTracking(1): not translated, it has no body.
    }

    /// `WildfireSync` (com/wildfire/common/networking/WildfireSync.java)
    pub mod wildfire_sync {
        use super::*;
        // MARKER: not translated, it uses `Marker` (org.slf4j).
        #[derive(Clone, Debug)]
        pub struct WildfireSync {
        }
        impl WildfireSync {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // WildfireSync.sendToAllClients(3): not translated, it uses Minecraft's `Avatar`.
        // WildfireSync.sendToAllClients(2): not translated, it uses Minecraft's `Avatar`.
        // WildfireSync.sendToClient(2): not translated, it uses Minecraft's `ServerPlayer`.
        // WildfireSync.sendToServer(2): not translated, it uses Minecraft's `Connection`.
        // WildfireSync.clientboundSyncType(1): not translated, its body couldn't be read: expected `:` but found `var3` (line 67).
        // WildfireSync.clientboundSyncPacket(1): not translated, its body couldn't be read: expected `:` but found `conf` (line 75).
        // WildfireSync.serverboundSyncType(1): not translated, its body couldn't be read: expected `:` but found `var3` (line 83).
        // WildfireSync.serverboundSyncPacket(1): not translated, its body couldn't be read: expected `:` but found `conf` (line 91).
    }

    /// `WildfireEventHandler` (com/wildfire/common/WildfireEventHandler.java)
    pub mod wildfire_event_handler {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct WildfireEventHandler {
        }
        impl WildfireEventHandler {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        // WildfireEventHandler.playerDisconnected(1): not translated, it uses Minecraft's `Player`.
        // WildfireEventHandler.onBeginTracking(2): not translated, it uses Minecraft's `Entity`.
        // WildfireEventHandler.onEntityLoad(1): not translated, it uses Minecraft's `Entity`.
    }

    /// `WildfireGender` (com/wildfire/common/WildfireGender.java)
    pub mod wildfire_gender {
        use super::*;
        // LOGGER: the logger. Log calls become comments.
        // COMMAND_PREFIX: not translated, it uses Minecraft's `Component`.
        #[derive(Clone, Debug)]
        pub struct WildfireGender {
        }
        impl WildfireGender {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // WildfireGender.getModVersion(0): not translated, unknown static LoaderAgnostics.INSTANCE.
        pub fn id(path: &str) -> JIdentifier {
            return JIdentifier::new("female_gender_mod", &path);
        }
        // WildfireGender.clientBoundPacket(1): not translated, it's generic.
        // WildfireGender.serverBoundPacket(1): not translated, it's generic.
        // WildfireGender.packet(1): not translated, it's generic.
    }

    /// `WildfireHelper` (com/wildfire/common/WildfireHelper.java)
    pub mod wildfire_helper {
        use super::*;
        // LOGGER: the logger. Log calls become comments.
        // SERVICE_CL: not translated, it uses `ClassLoader`.
        #[derive(Clone, Debug)]
        pub struct WildfireHelper {
        }
        impl WildfireHelper {
            pub fn new() -> Self {
                let mut s = Self {};
                panic!("UnsupportedOperationException");
                s
            }
        }
        pub fn round(num: f32, decimal_places: f32) -> f32 {
            let factor: f32 = ((10.0f64.powf((decimal_places as f64))) as f32);
            return (j_round_f(num * factor) as f32) / factor;
        }
        // WildfireHelper.toFormattedPercent(1): not translated, it uses Minecraft's `ItemAttributeModifiers`.ATTRIBUTE_MODIFIER_FORMAT.
        pub fn snap_to_step(value: f64, step_size: f64) -> f64 {
            return (j_round_d(value / step_size) as f64) * step_size;
        }
        // WildfireHelper.withAlternative(2): not translated, it's generic.
        // WildfireHelper.validatedVector(3): not translated, it uses Minecraft's `Codec`.
        // WildfireHelper.getService(1): not translated, it's generic.
        // WildfireHelper.getOptionalService(1): not translated, it's generic.
    }

    /// `WildfireLang` (com/wildfire/common/WildfireLang.java)
    pub mod wildfire_lang {
        use super::*;
        // The class itself isn't translated: its constants carry values. Its static parts are below.
        // WildfireLang.WildfireLang(3): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.WildfireLang(2): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.WildfireLang(1): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.getFallback(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.getTranslationKey(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.translateColored(1): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.translateColored(2): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.translate(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.translate(1): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.line(1): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.translateShort(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.translateDescription(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.simpleCommandException(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.dynamicCommandException(0): not translated, its class isn't translated (its constants carry values).
        // WildfireLang.parse(1): not translated, its body couldn't be read: expected `:` but found `nameable` (line 271).
    }

    /// `ModMenuIntegration` (com/wildfire/fabric/client/compat/ModMenuIntegration.java)
    pub mod mod_menu_integration {
        use super::*;
        // The class itself isn't translated: it implements `ModMenuApi` (com.terraformersmc.modmenu.api). Its static parts are below.
        // ModMenuIntegration.getModConfigScreenFactory(0): not translated, its class isn't translated (it implements `ModMenuApi` (com.terraformersmc.modmenu.api)).
    }

    /// `ModMenuIntegration.NotInWorldScreen` (com/wildfire/fabric/client/compat/ModMenuIntegration.java)
    pub mod mod_menu_integration_not_in_world_screen {
        use super::*;
        // The class itself isn't translated: it extends Minecraft's `ConfirmScreen`. Its static parts are below.
        // ModMenuIntegration.NotInWorldScreen.NotInWorldScreen(2): not translated, its class isn't translated (it extends Minecraft's `ConfirmScreen`).
        // ModMenuIntegration.NotInWorldScreen.addButtons(1): not translated, its class isn't translated (it extends Minecraft's `ConfirmScreen`).
        // ModMenuIntegration.NotInWorldScreen.onClose(0): not translated, its class isn't translated (it extends Minecraft's `ConfirmScreen`).
    }

    /// `FabricClientCommandHelper` (com/wildfire/fabric/client/FabricClientCommandHelper.java)
    pub mod fabric_client_command_helper {
        use super::*;
        // The class itself isn't translated: it implements `ClientCommandHelper` (com.wildfire.client.command). Its static parts are below.
        // FabricClientCommandHelper.literal(1): not translated, its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)).
        // FabricClientCommandHelper.argument(2): not translated, it's generic.
        // FabricClientCommandHelper.sendSystemMessage(2): not translated, its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)).
        // FabricClientCommandHelper.sendFailure(2): not translated, its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)).
        // FabricClientCommandHelper.getLevel(1): not translated, its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)).
        // FabricClientCommandHelper.getPlayer(1): not translated, its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)).
        // FabricClientCommandHelper.getMinecraft(1): not translated, its class isn't translated (it implements `ClientCommandHelper` (com.wildfire.client.command)).
    }

    /// `FabricClientHelper` (com/wildfire/fabric/client/FabricClientHelper.java)
    pub mod fabric_client_helper {
        use super::*;
        // The class itself isn't translated: it implements `ClientHelper` (com.wildfire.client). Its static parts are below.
        // STATE: not translated, it uses Fabric's `RenderStateDataKey`.
        // FEMALE_HURT: not translated, it uses Minecraft's `Holder`.
        // FabricClientHelper.registerSounds(0): not translated, it uses Minecraft's `SoundEvent`.
        // FabricClientHelper.femaleHurt(0): not translated, its class isn't translated (it implements `ClientHelper` (com.wildfire.client)).
        // FabricClientHelper.getRenderState(1): not translated, its class isn't translated (it implements `ClientHelper` (com.wildfire.client)).
    }

    /// `FabricKeyBindings` (com/wildfire/fabric/client/FabricKeyBindings.java)
    pub mod fabric_key_bindings {
        use super::*;
        // The class itself isn't translated: it implements `WildfireKeyBindings` (com.wildfire.client). Its static parts are below.
        // FabricKeyBindings.category(0): not translated, its class isn't translated (it implements `WildfireKeyBindings` (com.wildfire.client)).
        // FabricKeyBindings.configKey(0): not translated, its class isn't translated (it implements `WildfireKeyBindings` (com.wildfire.client)).
        // FabricKeyBindings.toggleKey(0): not translated, its class isn't translated (it implements `WildfireKeyBindings` (com.wildfire.client)).
    }

    /// `WildfireGenderClientFabric` (com/wildfire/fabric/client/WildfireGenderClientFabric.java)
    pub mod wildfire_gender_client_fabric {
        use super::*;
        // The class itself isn't translated: it implements Fabric's `ClientModInitializer`. Its static parts are below.
        // WildfireGenderClientFabric.onInitializeClient(0): not translated, its class isn't translated (it implements Fabric's `ClientModInitializer`).
        // WildfireGenderClientFabric.registerDebugEntry(1): not translated, its class isn't translated (it implements Fabric's `ClientModInitializer`).
        // WildfireGenderClientFabric.registerKeybindings(0): not translated, its class isn't translated (it implements Fabric's `ClientModInitializer`).
        // WildfireGenderClientFabric.registerClientEvents(0): not translated, its class isn't translated (it implements Fabric's `ClientModInitializer`).
        // WildfireGenderClientFabric.registerRenderLayers(4): not translated, its class isn't translated (it implements Fabric's `ClientModInitializer`).
    }

    /// `FabricServerCommandHelper` (com/wildfire/fabric/common/FabricServerCommandHelper.java)
    pub mod fabric_server_command_helper {
        use super::*;
        // The class itself isn't translated: it implements `ServerCommandHelper` (com.wildfire.common.command). Its static parts are below.
        // FabricServerCommandHelper.literal(1): not translated, its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)).
        // FabricServerCommandHelper.argument(2): not translated, it's generic.
        // FabricServerCommandHelper.getPlayer(1): not translated, its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)).
        // FabricServerCommandHelper.sendSystemMessage(2): not translated, its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)).
        // FabricServerCommandHelper.sendFailure(2): not translated, its class isn't translated (it implements `ServerCommandHelper` (com.wildfire.common.command)).
    }

    /// `LoaderAgnosticsFabric` (com/wildfire/fabric/common/LoaderAgnosticsFabric.java)
    pub mod loader_agnostics_fabric {
        use super::*;
        // The class itself isn't translated: it implements `LoaderAgnostics` (com.wildfire.common). Its static parts are below.
        // LoaderAgnosticsFabric.name(0): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.getLoaderVersion(0): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.getConfigDir(0): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.isDevelopmentEnv(0): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.getModVersion(1): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.onClient(0): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.readFromMannequin(1): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
        // LoaderAgnosticsFabric.writeToMannequin(2): not translated, its class isn't translated (it implements `LoaderAgnostics` (com.wildfire.common)).
    }

    /// `FabricNetworking` (com/wildfire/fabric/common/networking/FabricNetworking.java)
    pub mod fabric_networking {
        use super::*;
        // The class itself isn't translated: it implements `WildfireNetworking` (com.wildfire.common.networking). Its static parts are below.
        // VERSION: not translated, it uses Fabric's `Key`.
        // FabricNetworking.canSendToPlayer(2): not translated, its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)).
        // FabricNetworking.canSendToServer(2): not translated, its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)).
        // FabricNetworking.versionMatches(1): not translated, its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)).
        // FabricNetworking.sendToClient(2): not translated, its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)).
        // FabricNetworking.sendToServer(1): not translated, its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)).
        // FabricNetworking.playersTracking(1): not translated, its class isn't translated (it implements `WildfireNetworking` (com.wildfire.common.networking)).
    }

    /// `FabricSync` (com/wildfire/fabric/common/networking/FabricSync.java)
    pub mod fabric_sync {
        use super::*;
        #[derive(Clone, Debug)]
        pub struct FabricSync {
        }
        impl FabricSync {
            pub fn new() -> Self {
                let mut s = Self {};
                s
            }
        }
        // FabricSync.register(0): not translated, it uses Minecraft's `Type`.
        // FabricSync.registerClient(0): not translated, it uses Fabric's `ClientConfigurationConnectionEvents`.INIT.
        // FabricSync.registerPlay(2): not translated, it's generic.
        // FabricSync.registerConfig(2): not translated, it's generic.
    }

    /// `HelloConfigurationTask` (com/wildfire/fabric/common/networking/HelloConfigurationTask.java)
    pub mod hello_configuration_task {
        use super::*;
        // The class itself isn't translated: it extends `AbstractHelloConfigurationTask` (com.wildfire.common.networking.packets.hello). Its static parts are below.
        // HelloConfigurationTask.start(1): not translated, its class isn't translated (it extends `AbstractHelloConfigurationTask` (com.wildfire.common.networking.packets.hello)).
    }

    /// `WildfireGenderFabric` (com/wildfire/fabric/common/WildfireGenderFabric.java)
    pub mod wildfire_gender_fabric {
        use super::*;
        // The class itself isn't translated: it implements Fabric's `ModInitializer`. Its static parts are below.
        // AVATAR_ATTACHMENT: not translated, it uses Fabric's `AttachmentType`.
        // WildfireGenderFabric.onInitialize(0): not translated, its class isn't translated (it implements Fabric's `ModInitializer`).
    }

    /// JOML's Vector3f as a value (Java's methods change the vector; the translation writes the result back).
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub struct JVec3 {
        pub x: f32,
        pub y: f32,
        pub z: f32,
    }
    impl JVec3 {
        pub const fn new(x: f32, y: f32, z: f32) -> Self {
            Self { x, y, z }
        }
        pub fn add(self, o: JVec3) -> Self {
            Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
        }
        pub fn add3(self, x: f32, y: f32, z: f32) -> Self {
            Self::new(self.x + x, self.y + y, self.z + z)
        }
        pub fn sub(self, o: JVec3) -> Self {
            Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
        }
        pub fn mul_s(self, s: f32) -> Self {
            Self::new(self.x * s, self.y * s, self.z * s)
        }
        pub fn mul_v(self, o: JVec3) -> Self {
            Self::new(self.x * o.x, self.y * o.y, self.z * o.z)
        }
        pub fn negate(self) -> Self {
            Self::new(-self.x, -self.y, -self.z)
        }
        pub fn dot(self, o: JVec3) -> f32 {
            self.x * o.x + self.y * o.y + self.z * o.z
        }
        pub fn length(self) -> f32 {
            self.dot(self).sqrt()
        }
        pub fn length_squared(self) -> f32 {
            self.dot(self)
        }
        /// JOML's normalize: divides by the length (a zero vector becomes NaNs, as in Java).
        pub fn normalize(self) -> Self {
            let inv = 1.0 / self.length();
            self.mul_s(inv)
        }
        pub fn cross(self, o: JVec3) -> Self {
            Self::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
        }
        /// JOML's lerp: this + (other - this) * t.
        pub fn lerp(self, o: JVec3, t: f32) -> Self {
            Self::new(self.x + (o.x - self.x) * t, self.y + (o.y - self.y) * t, self.z + (o.z - self.z) * t)
        }
        pub fn distance(self, o: JVec3) -> f32 {
            self.sub(o).length()
        }
    }
    
    /// JOML's Quaternionf (x, y, z, w).
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct JQuat {
        pub x: f32,
        pub y: f32,
        pub z: f32,
        pub w: f32,
    }
    impl Default for JQuat {
        fn default() -> Self {
            Self::IDENTITY
        }
    }
    impl JQuat {
        pub const IDENTITY: JQuat = JQuat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
        pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
            Self { x, y, z, w }
        }
        /// `rotationX(angle)`: a turn about +X by `angle` radians (Axis.XP.rotation).
        pub fn rotation_x(a: f32) -> Self {
            let (s, c) = (a * 0.5).sin_cos();
            Self::new(s, 0.0, 0.0, c)
        }
        pub fn rotation_y(a: f32) -> Self {
            let (s, c) = (a * 0.5).sin_cos();
            Self::new(0.0, s, 0.0, c)
        }
        pub fn rotation_z(a: f32) -> Self {
            let (s, c) = (a * 0.5).sin_cos();
            Self::new(0.0, 0.0, s, c)
        }
        pub fn normalize(self) -> Self {
            let inv = 1.0 / (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
            Self::new(self.x * inv, self.y * inv, self.z * inv, self.w * inv)
        }
        /// this * q.
        pub fn mul(self, q: JQuat) -> Self {
            Self::new(
                self.w * q.x + self.x * q.w + self.y * q.z - self.z * q.y,
                self.w * q.y - self.x * q.z + self.y * q.w + self.z * q.x,
                self.w * q.z + self.x * q.y - self.y * q.x + self.z * q.w,
                self.w * q.w - self.x * q.x - self.y * q.y - self.z * q.z,
            )
        }
        pub fn rotate_x(self, a: f32) -> Self {
            self.mul(Self::rotation_x(a))
        }
        pub fn rotate_y(self, a: f32) -> Self {
            self.mul(Self::rotation_y(a))
        }
        pub fn rotate_z(self, a: f32) -> Self {
            self.mul(Self::rotation_z(a))
        }
    }
    
    /// JOML's Matrix3f, column-major, from three column vectors.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct JMat3 {
        pub m: [f32; 9],
    }
    impl JMat3 {
        pub fn from_cols(c0: JVec3, c1: JVec3, c2: JVec3) -> Self {
            Self { m: [c0.x, c0.y, c0.z, c1.x, c1.y, c1.z, c2.x, c2.y, c2.z] }
        }
    }
    
    /// JOML's Matrix4f: column-major, `m[col * 4 + row]`; `a.mul(b)` is a * b, and translate/rotate/scale
    /// multiply on the right, as JOML does.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct JMat4 {
        pub m: [f32; 16],
    }
    impl Default for JMat4 {
        fn default() -> Self {
            Self::IDENTITY
        }
    }
    impl JMat4 {
        pub const IDENTITY: JMat4 = JMat4 { m: [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0] };
        pub fn identity() -> Self {
            Self::IDENTITY
        }
        fn at(&self, row: usize, col: usize) -> f32 {
            self.m[col * 4 + row]
        }
        pub fn mul(self, r: JMat4) -> Self {
            let mut out = [0.0f32; 16];
            for col in 0..4 {
                for row in 0..4 {
                    let mut v = 0.0;
                    for k in 0..4 {
                        v += self.at(row, k) * r.at(k, col);
                    }
                    out[col * 4 + row] = v;
                }
            }
            Self { m: out }
        }
        pub fn translation(x: f32, y: f32, z: f32) -> Self {
            let mut t = Self::IDENTITY;
            t.m[12] = x;
            t.m[13] = y;
            t.m[14] = z;
            t
        }
        pub fn translate(self, x: f32, y: f32, z: f32) -> Self {
            self.mul(Self::translation(x, y, z))
        }
        pub fn translate_v(self, v: JVec3) -> Self {
            self.translate(v.x, v.y, v.z)
        }
        pub fn scaling(x: f32, y: f32, z: f32) -> Self {
            let mut t = Self::IDENTITY;
            t.m[0] = x;
            t.m[5] = y;
            t.m[10] = z;
            t
        }
        pub fn scale(self, x: f32, y: f32, z: f32) -> Self {
            self.mul(Self::scaling(x, y, z))
        }
        pub fn scale_s(self, s: f32) -> Self {
            self.scale(s, s, s)
        }
        /// The rotation a unit quaternion stands for.
        pub fn rotation(q: JQuat) -> Self {
            let (x, y, z, w) = (q.x, q.y, q.z, q.w);
            let (xx, yy, zz) = (x * x, y * y, z * z);
            let (xy, xz, yz, wx, wy, wz) = (x * y, x * z, y * z, w * x, w * y, w * z);
            Self {
                m: [
                    1.0 - 2.0 * (yy + zz), 2.0 * (xy + wz), 2.0 * (xz - wy), 0.0,
                    2.0 * (xy - wz), 1.0 - 2.0 * (xx + zz), 2.0 * (yz + wx), 0.0,
                    2.0 * (xz + wy), 2.0 * (yz - wx), 1.0 - 2.0 * (xx + yy), 0.0,
                    0.0, 0.0, 0.0, 1.0,
                ],
            }
        }
        pub fn rotate(self, q: JQuat) -> Self {
            self.mul(Self::rotation(q))
        }
        pub fn rotate_x(self, a: f32) -> Self {
            self.rotate(JQuat::rotation_x(a))
        }
        pub fn rotate_y(self, a: f32) -> Self {
            self.rotate(JQuat::rotation_y(a))
        }
        pub fn rotate_z(self, a: f32) -> Self {
            self.rotate(JQuat::rotation_z(a))
        }
        /// JOML's rotateXYZ: about X, then Y, then Z.
        pub fn rotate_xyz(self, x: f32, y: f32, z: f32) -> Self {
            self.rotate_x(x).rotate_y(y).rotate_z(z)
        }
        /// JOML's rotateAround(q, ox, oy, oz): about the point (ox, oy, oz).
        pub fn rotate_around(self, q: JQuat, ox: f32, oy: f32, oz: f32) -> Self {
            self.translate(ox, oy, oz).rotate(q).translate(-ox, -oy, -oz)
        }
        /// The general inverse (JOML's invert); a singular matrix gives infinities, as in Java.
        pub fn invert(self) -> Self {
            let a = &self.m;
            let mut inv = [0.0f32; 16];
            inv[0] = a[5] * a[10] * a[15] - a[5] * a[11] * a[14] - a[9] * a[6] * a[15] + a[9] * a[7] * a[14] + a[13] * a[6] * a[11] - a[13] * a[7] * a[10];
            inv[4] = -a[4] * a[10] * a[15] + a[4] * a[11] * a[14] + a[8] * a[6] * a[15] - a[8] * a[7] * a[14] - a[12] * a[6] * a[11] + a[12] * a[7] * a[10];
            inv[8] = a[4] * a[9] * a[15] - a[4] * a[11] * a[13] - a[8] * a[5] * a[15] + a[8] * a[7] * a[13] + a[12] * a[5] * a[11] - a[12] * a[7] * a[9];
            inv[12] = -a[4] * a[9] * a[14] + a[4] * a[10] * a[13] + a[8] * a[5] * a[14] - a[8] * a[6] * a[13] - a[12] * a[5] * a[10] + a[12] * a[6] * a[9];
            inv[1] = -a[1] * a[10] * a[15] + a[1] * a[11] * a[14] + a[9] * a[2] * a[15] - a[9] * a[3] * a[14] - a[13] * a[2] * a[11] + a[13] * a[3] * a[10];
            inv[5] = a[0] * a[10] * a[15] - a[0] * a[11] * a[14] - a[8] * a[2] * a[15] + a[8] * a[3] * a[14] + a[12] * a[2] * a[11] - a[12] * a[3] * a[10];
            inv[9] = -a[0] * a[9] * a[15] + a[0] * a[11] * a[13] + a[8] * a[1] * a[15] - a[8] * a[3] * a[13] - a[12] * a[1] * a[11] + a[12] * a[3] * a[9];
            inv[13] = a[0] * a[9] * a[14] - a[0] * a[10] * a[13] - a[8] * a[1] * a[14] + a[8] * a[2] * a[13] + a[12] * a[1] * a[10] - a[12] * a[2] * a[9];
            inv[2] = a[1] * a[6] * a[15] - a[1] * a[7] * a[14] - a[5] * a[2] * a[15] + a[5] * a[3] * a[14] + a[13] * a[2] * a[7] - a[13] * a[3] * a[6];
            inv[6] = -a[0] * a[6] * a[15] + a[0] * a[7] * a[14] + a[4] * a[2] * a[15] - a[4] * a[3] * a[14] - a[12] * a[2] * a[7] + a[12] * a[3] * a[6];
            inv[10] = a[0] * a[5] * a[15] - a[0] * a[7] * a[13] - a[4] * a[1] * a[15] + a[4] * a[3] * a[13] + a[12] * a[1] * a[7] - a[12] * a[3] * a[5];
            inv[14] = -a[0] * a[5] * a[14] + a[0] * a[6] * a[13] + a[4] * a[1] * a[14] - a[4] * a[2] * a[13] - a[12] * a[1] * a[6] + a[12] * a[2] * a[5];
            inv[3] = -a[1] * a[6] * a[11] + a[1] * a[7] * a[10] + a[5] * a[2] * a[11] - a[5] * a[3] * a[10] - a[9] * a[2] * a[7] + a[9] * a[3] * a[6];
            inv[7] = a[0] * a[6] * a[11] - a[0] * a[7] * a[10] - a[4] * a[2] * a[11] + a[4] * a[3] * a[10] + a[8] * a[2] * a[7] - a[8] * a[3] * a[6];
            inv[11] = -a[0] * a[5] * a[11] + a[0] * a[7] * a[9] + a[4] * a[1] * a[11] - a[4] * a[3] * a[9] - a[8] * a[1] * a[7] + a[8] * a[3] * a[5];
            inv[15] = a[0] * a[5] * a[10] - a[0] * a[6] * a[9] - a[4] * a[1] * a[10] + a[4] * a[2] * a[9] + a[8] * a[1] * a[6] - a[8] * a[2] * a[5];
            let det = a[0] * inv[0] + a[1] * inv[4] + a[2] * inv[8] + a[3] * inv[12];
            let d = 1.0 / det;
            for v in inv.iter_mut() {
                *v *= d;
            }
            Self { m: inv }
        }
        /// The point v moved by this matrix (w = 1).
        pub fn transform_position(&self, v: JVec3) -> JVec3 {
            JVec3::new(
                self.at(0, 0) * v.x + self.at(0, 1) * v.y + self.at(0, 2) * v.z + self.at(0, 3),
                self.at(1, 0) * v.x + self.at(1, 1) * v.y + self.at(1, 2) * v.z + self.at(1, 3),
                self.at(2, 0) * v.x + self.at(2, 1) * v.y + self.at(2, 2) * v.z + self.at(2, 3),
            )
        }
        /// The direction v turned by this matrix (w = 0).
        pub fn transform_direction(&self, v: JVec3) -> JVec3 {
            JVec3::new(
                self.at(0, 0) * v.x + self.at(0, 1) * v.y + self.at(0, 2) * v.z,
                self.at(1, 0) * v.x + self.at(1, 1) * v.y + self.at(1, 2) * v.z,
                self.at(2, 0) * v.x + self.at(2, 1) * v.y + self.at(2, 2) * v.z,
            )
        }
        /// JOML's set3x3: the upper-left 3x3 from `m`, the rest kept.
        pub fn set3x3(self, m: JMat3) -> Self {
            let mut out = self;
            for col in 0..3 {
                for row in 0..3 {
                    out.m[col * 4 + row] = m.m[col * 3 + row];
                }
            }
            out
        }
        /// JOML's transpose3x3: the upper-left 3x3 transposed, the rest kept.
        pub fn transpose3x3(self) -> Self {
            let mut out = self;
            for col in 0..3 {
                for row in 0..3 {
                    out.m[col * 4 + row] = self.m[row * 4 + col];
                }
            }
            out
        }
        pub fn get_translation(&self) -> JVec3 {
            JVec3::new(self.m[12], self.m[13], self.m[14])
        }
    }
    
    /// Minecraft's PoseStack: a stack of matrices (normals aren't kept: Horizon's hand renderer takes one matrix).
    #[derive(Clone, Debug)]
    pub struct JPoseStack {
        pub stack: Vec<JMat4>,
    }
    impl Default for JPoseStack {
        fn default() -> Self {
            Self { stack: vec![JMat4::IDENTITY] }
        }
    }
    impl JPoseStack {
        pub fn new() -> Self {
            Self::default()
        }
        pub fn of(m: JMat4) -> Self {
            Self { stack: vec![m] }
        }
        fn top(&mut self) -> &mut JMat4 {
            self.stack.last_mut().expect("PoseStack is empty")
        }
        pub fn push_pose(&mut self) {
            let m = *self.top();
            self.stack.push(m);
        }
        pub fn pop_pose(&mut self) {
            self.stack.pop();
        }
        /// Writes the top matrix (Java changed `pose.last().pose()` in place).
        pub fn set_last(&mut self, m: JMat4) {
            *self.top() = m;
        }
        pub fn last_pose(&self) -> JMat4 {
            *self.stack.last().expect("PoseStack is empty")
        }
        pub fn set_identity(&mut self) {
            *self.top() = JMat4::IDENTITY;
        }
        pub fn translate(&mut self, x: f32, y: f32, z: f32) {
            let m = self.top();
            *m = m.translate(x, y, z);
        }
        pub fn scale(&mut self, x: f32, y: f32, z: f32) {
            let m = self.top();
            *m = m.scale(x, y, z);
        }
        pub fn mul_pose(&mut self, q: JQuat) {
            let m = self.top();
            *m = m.rotate(q);
        }
        pub fn mul_pose_matrix(&mut self, r: JMat4) {
            let m = self.top();
            *m = m.mul(r);
        }
        pub fn rotate_around(&mut self, q: JQuat, x: f32, y: f32, z: f32) {
            let m = self.top();
            *m = m.rotate_around(q, x, y, z);
        }
    }
    
    #[cfg(test)]
    mod joml_tests {
        use super::*;
    
        fn close(a: JVec3, b: JVec3) -> bool {
            (a.x - b.x).abs() < 1e-5 && (a.y - b.y).abs() < 1e-5 && (a.z - b.z).abs() < 1e-5
        }
    
        #[test]
        fn rotations_turn_axes_as_joml_does() {
            let q = JQuat::rotation_x(std::f32::consts::FRAC_PI_2);
            // A positive turn about X takes +Y to +Z (right-handed), as JOML's rotationX.
            assert!(close(JMat4::rotation(q).transform_position(JVec3::new(0.0, 1.0, 0.0)), JVec3::new(0.0, 0.0, 1.0)));
            let q = JQuat::rotation_y(std::f32::consts::FRAC_PI_2);
            assert!(close(JMat4::rotation(q).transform_position(JVec3::new(0.0, 0.0, 1.0)), JVec3::new(1.0, 0.0, 0.0)));
            let q = JQuat::rotation_z(std::f32::consts::FRAC_PI_2);
            assert!(close(JMat4::rotation(q).transform_position(JVec3::new(1.0, 0.0, 0.0)), JVec3::new(0.0, 1.0, 0.0)));
        }
    
        #[test]
        fn translate_then_rotate_multiplies_on_the_right() {
            // JOML: new Matrix4f().translate(1, 0, 0).rotateZ(90) moves (1, 0, 0) to (1, 1, 0).
            let m = JMat4::identity().translate(1.0, 0.0, 0.0).rotate_z(std::f32::consts::FRAC_PI_2);
            assert!(close(m.transform_position(JVec3::new(1.0, 0.0, 0.0)), JVec3::new(1.0, 1.0, 0.0)));
        }
    
        #[test]
        fn invert_undoes() {
            let m = JMat4::identity().translate(1.0, 2.0, 3.0).rotate_x(0.7).rotate_y(-0.3).scale(2.0, 0.5, 1.5);
            let p = JVec3::new(0.3, -1.2, 4.0);
            assert!(close(m.invert().transform_position(m.transform_position(p)), p));
            assert!(close(m.mul(m.invert()).transform_position(p), p));
        }
    
        #[test]
        fn rotate_around_keeps_its_point() {
            let m = JMat4::identity().rotate_around(JQuat::rotation_y(1.1), 0.5, 0.25, 0.0);
            assert!(close(m.transform_position(JVec3::new(0.5, 0.25, 0.0)), JVec3::new(0.5, 0.25, 0.0)));
        }
    
        #[test]
        fn pose_stack_push_pop() {
            let mut p = JPoseStack::new();
            p.translate(1.0, 0.0, 0.0);
            p.push_pose();
            p.scale(2.0, 2.0, 2.0);
            assert!(close(p.last_pose().transform_position(JVec3::new(1.0, 0.0, 0.0)), JVec3::new(3.0, 0.0, 0.0)));
            p.pop_pose();
            assert!(close(p.last_pose().transform_position(JVec3::new(1.0, 0.0, 0.0)), JVec3::new(2.0, 0.0, 0.0)));
        }
    
        #[test]
        fn quaternion_matrix_agrees_with_axis_turns() {
            let q = JQuat::rotation_x(0.4).mul(JQuat::rotation_y(-0.9));
            let a = JMat4::rotation(q);
            let b = JMat4::identity().rotate_x(0.4).rotate_y(-0.9);
            let p = JVec3::new(1.0, 2.0, 3.0);
            assert!(close(a.transform_position(p), b.transform_position(p)));
        }
    
        #[test]
        fn set3x3_and_transpose() {
            let m3 = JMat3::from_cols(JVec3::new(0.0, 1.0, 0.0), JVec3::new(-1.0, 0.0, 0.0), JVec3::new(0.0, 0.0, 1.0));
            let m = JMat4::identity().set3x3(m3);
            assert!(close(m.transform_position(JVec3::new(1.0, 0.0, 0.0)), JVec3::new(0.0, 1.0, 0.0)));
            assert!(close(m.transpose3x3().transform_position(JVec3::new(0.0, 1.0, 0.0)), JVec3::new(1.0, 0.0, 0.0)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_set() {
        assert_eq!(ID, "female_gender_mod");
        assert!(!NAME.is_empty());
        assert!(KEYS.iter().all(|[n, _, d]| !n.is_empty() && d.starts_with("key.")));
    }
}
