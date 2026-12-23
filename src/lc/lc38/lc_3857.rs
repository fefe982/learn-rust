// https://leetcode.com/problems/minimum-cost-to-split-into-ones/
// 3857. Minimum Cost to Split into Ones
pub struct Solution;
impl Solution {
    pub fn min_cost(n: i32) -> i32 {
        n * (n - 1) / 2
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_cost() {
        assert_eq!(Solution::min_cost(3), 3);
        assert_eq!(Solution::min_cost(4), 6);
    }
}
