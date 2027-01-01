// https://leetcode.com/problems/longest-balanced-substring-after-one-swap/
// 3900. Longest Balanced Substring After One Swap
pub struct Solution;
impl Solution {
    pub fn longest_balanced(s: String) -> i32 {
        let s = s.as_bytes();
        let n = s.len();
        let mut z = Vec::with_capacity(n + 1);
        let mut o = Vec::with_capacity(n + 1);
        let mut c0 = 0;
        let mut c1 = 0;
        z.push(0);
        o.push(0);
        for i in 1..=n {
            if s[i - 1] == b'0' {
                c0 += 1;
            } else {
                c1 += 1;
            }
            z.push(c0);
            o.push(c1);
        }
        let mut max = 0;
        let offset = n + 2;
        let mut idx = vec![usize::MAX; 2 * n + 5];
        let mut idx0 = vec![usize::MAX; 2 * n + 5];
        let mut idx1 = vec![usize::MAX; 2 * n + 5];
        idx[offset] = 0;
        for i in 0..n {
            let d = o[i + 1] as isize - z[i + 1] as isize;
            let key = (d + offset as isize) as usize;
            if idx[key] != usize::MAX {
                let j = idx[key];
                max = max.max(i - j + 1);
            }
            let key_plus = key + 2;
            if idx[key_plus] != usize::MAX {
                let j = idx[key_plus];
                if c1 > o[i + 1] - o[j] {
                    max = max.max(i - j + 1);
                } else if idx1[key_plus] != usize::MAX {
                    let jj = idx1[key_plus];
                    max = max.max(i - jj + 1);
                }
            }
            let key_minus = key - 2;
            if idx[key_minus] != usize::MAX {
                let j = idx[key_minus];
                if c0 > z[i + 1] - z[j] {
                    max = max.max(i - j + 1);
                } else if idx0[key_minus] != usize::MAX {
                    let jj = idx0[key_minus];
                    max = max.max(i - jj + 1);
                }
            }
            if idx[key] == usize::MAX {
                idx[key] = i + 1;
            }
            if z[i + 1] > 0 && idx0[key] == usize::MAX {
                idx0[key] = i + 1;
            }
            if o[i + 1] > 0 && idx1[key] == usize::MAX {
                idx1[key] = i + 1;
            }
        }
        max as i32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn longest_balanced() {
        assert_eq!(Solution::longest_balanced("10001100100011".to_string()), 12);
        assert_eq!(Solution::longest_balanced("01111100".to_string()), 6);
        assert_eq!(Solution::longest_balanced("100001".to_string()), 4);
        assert_eq!(Solution::longest_balanced("111".to_string()), 0);
        assert_eq!(Solution::longest_balanced("01".to_string()), 2);
        assert_eq!(Solution::longest_balanced("000".to_string()), 0);
        assert_eq!(Solution::longest_balanced("01".repeat(50_000)), 100_000);
    }
}
