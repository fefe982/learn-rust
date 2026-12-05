// https://leetcode.com/problems/minimum-cost-to-make-two-binary-strings-equal/
// 3800. Minimum Cost to Make Two Binary Strings Equal
pub struct Solution;
impl Solution {
    pub fn minimum_cost(s: String, t: String, flip_cost: i32, swap_cost: i32, cross_cost: i32) -> i64 {
        let mut d0 = 0;
        let mut d1 = 0;
        for (cs, ct) in s.chars().zip(t.chars()) {
            if cs != ct {
                if cs == '0' {
                    d0 += 1;
                } else {
                    d1 += 1;
                }
            }
        }
        let flip_cost = flip_cost as i64;
        let swap_cost = swap_cost as i64;
        let cross_cost = cross_cost as i64;
        let mut ans = 0;
        let dmin = d0.min(d1);
        if flip_cost * 2 < swap_cost {
            ans += dmin as i64 * flip_cost * 2;
        } else {
            ans += dmin as i64 * swap_cost;
        }
        let mut dleft = d0.max(d1) - dmin;
        let dpair = dleft / 2;
        dleft = dleft % 2;
        if flip_cost * 2 < swap_cost + cross_cost {
            ans += dpair as i64 * flip_cost * 2;
        } else {
            ans += dpair as i64 * (swap_cost + cross_cost);
        }
        ans += dleft as i64 * flip_cost;
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimum_cost() {
        assert_eq!(
            Solution::minimum_cost("01000".to_string(), "10111".to_string(), 10, 2, 2),
            16
        );
        assert_eq!(
            Solution::minimum_cost("001".to_string(), "110".to_string(), 2, 100, 100),
            6
        );
        assert_eq!(
            Solution::minimum_cost("1010".to_string(), "1010".to_string(), 5, 5, 5),
            0
        );
    }
}
