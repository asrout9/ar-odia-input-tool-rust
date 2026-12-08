//! Cost-weighted Levenshtein edit distance calculator with 26x26 asymmetric matrices.

#[derive(Debug, Clone)]
pub struct EditDistance {
    del_matrix: [[i32; 26]; 26],
    ins_matrix: [[i32; 26]; 26],
    sub_matrix: [[i32; 26]; 26],
    pub initialized: bool,
}

impl Default for EditDistance {
    fn default() -> Self {
        Self::new()
    }
}

impl EditDistance {
    pub fn new() -> Self {
        let del_matrix = [[5; 26]; 26];
        let ins_matrix = [[5; 26]; 26];
        let mut sub_matrix = [[5; 26]; 26];

        for i in 0..26 {
            sub_matrix[i][i] = 0;
        }

        Self {
            del_matrix,
            ins_matrix,
            sub_matrix,
            initialized: false,
        }
    }

    pub fn set_matrices(
        &mut self,
        deletion: &[Vec<i32>],
        insertion: &[Vec<i32>],
        substitution: &[Vec<i32>],
    ) {
        for (i, row) in deletion.iter().take(26).enumerate() {
            for (j, &val) in row.iter().take(26).enumerate() {
                self.del_matrix[i][j] = val;
            }
        }
        for (i, row) in insertion.iter().take(26).enumerate() {
            for (j, &val) in row.iter().take(26).enumerate() {
                self.ins_matrix[i][j] = val;
            }
        }
        for (i, row) in substitution.iter().take(26).enumerate() {
            for (j, &val) in row.iter().take(26).enumerate() {
                self.sub_matrix[i][j] = val;
            }
        }
        self.initialized = true;
    }

    #[inline]
    fn normalize(c: u8) -> u8 {
        if c.is_ascii_uppercase() {
            c + 32
        } else {
            c
        }
    }

    #[inline]
    fn get_substitution_cost(&self, c1: u8, c2: u8) -> i32 {
        let c1 = Self::normalize(c1);
        let c2 = Self::normalize(c2);
        if !(b'a'..=b'z').contains(&c1) || !(b'a'..=b'z').contains(&c2) {
            return if c1 == c2 { 0 } else { 5 };
        }
        let mut i = (c1 - b'a') as usize;
        let mut j = (c2 - b'a') as usize;
        if j < i && self.sub_matrix[i][j] == 5 {
            std::mem::swap(&mut i, &mut j);
        }
        self.sub_matrix[i][j]
    }

    #[inline]
    fn get_deletion_cost(&self, c_prev: u8, c: u8) -> i32 {
        let c_prev = Self::normalize(c_prev);
        let c = Self::normalize(c);
        if !(b'a'..=b'z').contains(&c_prev) || !(b'a'..=b'z').contains(&c) {
            return 5;
        }
        self.del_matrix[(c_prev - b'a') as usize][(c - b'a') as usize]
    }

    #[inline]
    fn get_insertion_cost(&self, c1: u8, c2: u8) -> i32 {
        let c1 = Self::normalize(c1);
        let c2 = Self::normalize(c2);
        if !(b'a'..=b'z').contains(&c1) || !(b'a'..=b'z').contains(&c2) {
            return 5;
        }
        self.ins_matrix[(c1 - b'a') as usize][(c2 - b'a') as usize]
    }

    pub fn calculate(&self, s1: &str, s2: &str) -> i32 {
        let b1 = s1.as_bytes();
        let b2 = s2.as_bytes();
        let len1 = b1.len();
        let len2 = b2.len();

        if len1 == 0 {
            return (len2 * 5) as i32;
        }
        if len2 == 0 {
            return (len1 * 5) as i32;
        }

        let mut dp: Vec<i32> = (0..=len1).map(|j| (5 * j) as i32).collect();

        for l in 0..len2 {
            let mut diag = dp[0];
            dp[0] += 5;

            for n in 0..len1 {
                let sub = diag + self.get_substitution_cost(b1[n], b2[l]);
                let del = dp[n] + if n == 0 { 5 } else { self.get_deletion_cost(b1[n - 1], b1[n]) };
                let ins = dp[n + 1] + self.get_insertion_cost(b1[n], b2[l]);

                let min_cost = sub.min(del).min(ins);
                diag = dp[n + 1];
                dp[n + 1] = min_cost;
            }
        }

        dp[len1]
    }
}
