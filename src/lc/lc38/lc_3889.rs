// https://leetcode.com/problems/mirror-frequency-distance/
// 3889. Mirror Frequency Distance
pub struct Solution;
impl Solution {
    pub fn mirror_frequency(s: String) -> i32 {
        let mut cnt: Vec<i32> = vec![0; 23];
        for c in s.chars() {
            let c = c as u8;
            match c {
                b'0'..=b'4' => cnt[(c - b'0') as usize + 13] += 1,
                b'5'..=b'9' => cnt[(b'9' - c) as usize + 13] -= 1,
                b'a'..=b'm' => cnt[(c - b'a') as usize] += 1,
                b'n'..=b'z' => cnt[(b'z' - c) as usize] -= 1,
                _ => (),
            }
        }
        cnt.into_iter().map(|x| x.abs()).sum()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mirror_frequency() {
        assert_eq!(Solution::mirror_frequency("ab1z9".to_string()), 3);
        assert_eq!(Solution::mirror_frequency("4m7n".to_string()), 2);
        assert_eq!(Solution::mirror_frequency("byby".to_string()), 0);
    }
}
