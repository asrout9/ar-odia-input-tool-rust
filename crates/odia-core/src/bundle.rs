//! Binary language bundle loader for AR Odia Input Tool.

use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Cursor, Read};
use std::path::Path;

use crate::edit_distance::EditDistance;

pub struct BundleData {
    pub deletion_matrix: Vec<Vec<i32>>,
    pub insertion_matrix: Vec<Vec<i32>>,
    pub substitution_matrix: Vec<Vec<i32>>,
    pub rule_tables: HashMap<String, Vec<String>>,
    pub definitive_words: HashMap<String, Vec<String>>,
    pub foreign_words: HashMap<String, Vec<String>>,
    pub abbreviation_words: HashMap<String, Vec<String>>,
    pub negative_words: HashMap<String, bool>,
    pub phonetic_dict: HashMap<String, Vec<DictEntry>>,
    pub all_known_words: HashMap<String, i32>,
}

#[derive(Debug, Clone)]
pub struct DictEntry {
    pub word: String,
    pub frequency: i32,
}

pub struct BundleReader;

impl BundleReader {
    fn read_u16<R: Read>(reader: &mut R) -> io::Result<u16> {
        let mut buf = [0u8; 2];
        reader.read_exact(&mut buf)?;
        Ok(u16::from_le_bytes(buf))
    }

    fn read_u32<R: Read>(reader: &mut R) -> io::Result<u32> {
        let mut buf = [0u8; 4];
        reader.read_exact(&mut buf)?;
        Ok(u32::from_le_bytes(buf))
    }

    fn read_i32<R: Read>(reader: &mut R) -> io::Result<i32> {
        let mut buf = [0u8; 4];
        reader.read_exact(&mut buf)?;
        Ok(i32::from_le_bytes(buf))
    }

    fn read_str<R: Read>(reader: &mut R) -> io::Result<String> {
        let len = Self::read_u16(reader)? as usize;
        if len == 0 {
            return Ok(String::new());
        }
        let mut buf = vec![0u8; len];
        reader.read_exact(&mut buf)?;
        String::from_utf8(buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    fn read_wstr<R: Read>(reader: &mut R) -> io::Result<String> {
        let char_count = Self::read_u16(reader)? as usize;
        if char_count == 0 {
            return Ok(String::new());
        }
        let mut u16_buf = vec![0u16; char_count];
        let mut byte_buf = vec![0u8; char_count * 2];
        reader.read_exact(&mut byte_buf)?;
        for i in 0..char_count {
            u16_buf[i] = u16::from_le_bytes([byte_buf[i * 2], byte_buf[i * 2 + 1]]);
        }
        String::from_utf16(&u16_buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    pub fn load_from_file<P: AsRef<Path>>(path: P, ed_calc: &mut EditDistance) -> io::Result<BundleData> {
        let mut file = File::open(path)?;
        Self::load_from_reader(&mut file, ed_calc)
    }

    pub fn load_from_bytes(bytes: &[u8], ed_calc: &mut EditDistance) -> io::Result<BundleData> {
        let mut cursor = Cursor::new(bytes);
        Self::load_from_reader(&mut cursor, ed_calc)
    }

    pub fn load_from_reader<R: Read>(file: &mut R, ed_calc: &mut EditDistance) -> io::Result<BundleData> {
        let mut magic = [0u8; 4];
        file.read_exact(&mut magic)?;
        if &magic != b"ODIA" {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Invalid bundle magic"));
        }

        let version = Self::read_u32(file)?;
        if version != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Unsupported bundle version: {}", version),
            ));
        }

        // 1. Edit distance matrices (3 x 26 x 26 int32)
        let mut del = vec![vec![0i32; 26]; 26];
        let mut ins = vec![vec![0i32; 26]; 26];
        let mut sub = vec![vec![0i32; 26]; 26];

        for i in 0..26 {
            for j in 0..26 {
                del[i][j] = Self::read_i32(file)?;
            }
        }
        for i in 0..26 {
            for j in 0..26 {
                ins[i][j] = Self::read_i32(file)?;
            }
        }
        for i in 0..26 {
            for j in 0..26 {
                sub[i][j] = Self::read_i32(file)?;
            }
        }
        ed_calc.set_matrices(&del, &ins, &sub);

        // 2. Rule tables
        let mut rule_tables = HashMap::new();
        let rule_tables_count = Self::read_u32(file)?;
        for _ in 0..rule_tables_count {
            let name = Self::read_str(file)?;
            let item_count = Self::read_u32(file)?;
            let mut items = Vec::with_capacity(item_count as usize);
            for _ in 0..item_count {
                items.push(Self::read_str(file)?);
            }
            rule_tables.insert(name, items);
        }

        // 3. Wordlists
        let mut definitive_words = HashMap::new();
        let mut foreign_words = HashMap::new();
        let mut abbreviation_words = HashMap::new();
        let mut negative_words = HashMap::new();

        let wl_count = Self::read_u32(file)?;
        for _ in 0..wl_count {
            let wname = Self::read_str(file)?;
            let count = Self::read_u32(file)?;

            for _ in 0..count {
                let key = Self::read_str(file)?;
                let v_count = Self::read_u16(file)?;
                let mut vals = Vec::with_capacity(v_count as usize);
                for _ in 0..v_count {
                    let val = Self::read_wstr(file)?;
                    if wname == "Negative" {
                        negative_words.insert(val, true);
                    } else {
                        vals.push(val);
                    }
                }
                match wname.as_str() {
                    "Definitive" => {
                        definitive_words.insert(key, vals);
                    }
                    "Foreign" => {
                        foreign_words.insert(key, vals);
                    }
                    "Abbreviations" => {
                        abbreviation_words.insert(key, vals);
                    }
                    _ => {}
                }
            }
        }

        // 4. Phonetic Dictionary
        let dict_count = Self::read_u32(file)?;
        let mut phonetic_dict = HashMap::with_capacity(dict_count as usize);
        let mut all_known_words = HashMap::new();

        for _ in 0..dict_count {
            let key = Self::read_str(file)?;
            let v_count = Self::read_u16(file)?;
            let mut entries = Vec::with_capacity(v_count as usize);

            for _ in 0..v_count {
                let word = Self::read_wstr(file)?;
                let freq = Self::read_i32(file)?;

                let entry_max = all_known_words.entry(word.clone()).or_insert(freq);
                if freq > *entry_max {
                    *entry_max = freq;
                }
                entries.push(DictEntry { word, frequency: freq });
            }
            phonetic_dict.insert(key, entries);
        }

        Ok(BundleData {
            deletion_matrix: del,
            insertion_matrix: ins,
            substitution_matrix: sub,
            rule_tables,
            definitive_words,
            foreign_words,
            abbreviation_words,
            negative_words,
            phonetic_dict,
            all_known_words,
        })
    }
}
