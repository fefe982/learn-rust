// https://leetcode.com/problems/minimum-lights-to-illuminate-a-road/
// 3964. Minimum Lights to Illuminate a Road
pub struct Solution;
impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let ln = lights.len();
        let mut d = vec![0; ln + 1];
        for (i, l) in lights.into_iter().enumerate() {
            if l == 0 {
                continue;
            }
            let s = i.saturating_sub(l as usize);
            let e = (i + l as usize + 1).min(ln);
            d[s] += 1;
            d[e] -= 1;
        }
        let mut ans = 0;
        let mut len = 0;
        let mut l = 0;
        for i in 0..ln {
            l += d[i];
            if l == 0 {
                len += 1;
            } else if l > 0 {
                ans += (len + 2) / 3;
                len = 0;
            }
        }
        ans + (len + 2) / 3
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_lights() {
        assert_eq!(Solution::min_lights(vec![0, 0, 0, 0]), 2);
        assert_eq!(Solution::min_lights(vec![0, 0, 0, 2, 0]), 1);
    }
}
