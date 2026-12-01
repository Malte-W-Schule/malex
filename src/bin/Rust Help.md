In Rust bezeichnen **`i`**, **`u`** und **`f`** die drei großen Gruppen der primitiven Zahlentypen (Zweierkomplement-Ganzzahlen und IEEE-754-Gleitkommazahlen). Die Zahl dahinter gibt die **Bitbreite** an.

| Präfix | Bedeutung | Typen | Wertebereich / Details | Typischer Einsatz |
| :--- | :--- | :--- | :--- | :--- |
| **`i`** | **Signed Integer** (vorzeichenbehaftete Ganzzahl: negativ & positiv) | `i8`, `i16`, `i32`, `i64`, `i128`, `isize` | $-2^{n-1}$ bis $2^{n-1}-1$ (`i32` ist Rusts Standard für Ganzzahlen; `isize` entspricht der CPU-Architektur: 64-Bit auf 64-Bit-Systemen) | Koordinaten, Differenzen, Geschwindigkeiten, allgemein alles, was negativ werden kann. |
| **`u`** | **Unsigned Integer** (vorzeichenlose Ganzzahl: nur $\ge 0$) | `u8`, `u16`, `u32`, `u64`, `u128`, `usize` | $0$ bis $2^n - 1$ (`usize` ist Standard für Array-/Vec-Indizes und Speichergrößen; `u8` für Bytes/Farbwerte `0..=255`) | Array-Indizes (`usize`), Lebenspunkte, Zähler, Byte-Puffer, Bitmasken. |
| **`f`** | **Floating-Point** (Gleitkommazahl mit Nachkommastellen) | `f32`, `f64` | `f32`: einfache Genauigkeit (~6–7 Nachkommastellen)<br>`f64`: doppelte Genauigkeit (~15–17 Stellen, Rusts Standard für Kommazahlen) | Physik, Positionen, Winkel, Shader-Uniforms (`f32` ist Standard in `macroquad` und auf GPUs). |

---

### Weitere wichtige Basis-Datentypen in Rust (falls du sie gleich mitbrauchst)

* **`bool`:** Wahrheitswert (`true` oder `false`, 1 Byte).
* **`char`:** Einzelnes Unicode-Zeichen (4 Bytes, in einfachen Anführungszeichen: `'a'`, `'🦀'`).
* **`str` / `&str`:** Unveränderlicher String-Slice (Zeiger + Länge auf UTF-8-Text, z. B. `"Hallo"`).
* **`String`:** Veränderbarer, auf dem Heap allokierter UTF-8-Text (wächst dynamisch).
* **Tupel `(T1, T2, ...)`:** Feste Sammlung unterschiedlicher Typen, z. B. `let pos: (f32, f32) = (10.0, 20.0);`.
* **Array `[T; N]`:** Feste Länge zur Compile-Zeit auf dem Stack, z. B. `[u8; 4]`.
* **`Vec<T>`:** Dynamisch wachsende Liste auf dem Heap (wie in deinem Partikel-Code `Vec<PixelSpark>`).
* **`Option<T>` & `Result<T, E>`:** Rusts Ersatz für `null` (`Some(wert)` oder `None`) und Exceptions (`Ok(wert)` oder `Err(fehler)`).

**Faustregel für dein `macroquad`-Spiel:** Für alles rund um Positionen, Timer, Bildschirmkoordinaten und Shader nimmst du **`f32`**, für Indizes in `Vec`s **`usize`** und für Zähler/HP/Runden meist **`u32`** oder **`i32`**.