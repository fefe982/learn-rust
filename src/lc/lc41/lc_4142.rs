// https://leetcode.com/problems/smallest-balanced-split-queries/
// 4142. Smallest Balanced Split Queries
pub struct Solution;
impl Solution {
    pub fn balanced_splits(s: String, queries: Vec<String>) -> Vec<i32> {
        let s = s.as_bytes();
        let mut pre = vec![0; s.len()];
        let mut m = 0;
        for i in 0..s.len() {
            m |= 1 << (s[i] - b'a');
            pre[i] = m;
        }
        let mut suf = vec![0; s.len()];
        m = 0;
        for i in (0..s.len()).rev() {
            m |= 1 << (s[i] - b'a');
            suf[i] = m;
        }
        let mut cache = vec![-2; 26 * 26];
        let mut ans = Vec::with_capacity(queries.len());
        let check = |m: usize, i: usize| -> std::cmp::Ordering {
            let a = (pre[i] & m).count_ones();
            let b = (suf[i + 1] & m).count_ones();
            a.cmp(&b)
        };
        for q in queries {
            let q = q.as_bytes();
            let is = (q[0] - b'a') as usize;
            let ie = (q[1] - b'a') as usize;
            let idxc = is * 26 + ie;
            if cache[idxc] != -2 {
                ans.push(cache[idxc]);
                continue;
            }
            let mut low = 0;
            let m = ((1 << (ie + 1)) - 1) ^ ((1 << is) - 1);
            match check(m, 0) {
                std::cmp::Ordering::Equal => {
                    ans.push(0);
                    cache[idxc] = 0;
                    continue;
                }
                std::cmp::Ordering::Greater => {
                    ans.push(-1);
                    cache[idxc] = -1;
                    continue;
                }
                _ => {}
            }
            let mut high = s.len() - 2;
            let mut eq = false;
            match check(m, high) {
                std::cmp::Ordering::Equal => eq = true,
                std::cmp::Ordering::Less => {
                    ans.push(-1);
                    cache[idxc] = -1;
                    continue;
                }
                _ => {}
            }
            while low + 1 < high {
                let mid = (low + high) >> 1;
                match check(m, mid) {
                    std::cmp::Ordering::Equal => {
                        high = mid;
                        eq = true;
                    }
                    std::cmp::Ordering::Greater => high = mid,
                    std::cmp::Ordering::Less => low = mid,
                }
            }
            if eq {
                ans.push(high as i32);
                cache[idxc] = high as i32;
            } else {
                ans.push(-1);
                cache[idxc] = -1;
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn balanced_splits() {
        assert_eq!(
            Solution::balanced_splits("abcba".to_string(), vec_str!["ac", "aa", "bb", "yz"]),
            vec![-1, 0, 1, 0]
        );
        assert_eq!(
            Solution::balanced_splits("aabbc".to_string(), vec_str!["ac", "ab", "cc", "dz"]),
            vec![2, 1, -1, 0]
        );
        assert_eq!(
            Solution::balanced_splits("ab".to_string(), vec_str!["ab", "aa", "yz"]),
            vec![0, -1, 0]
        );
    }
}
