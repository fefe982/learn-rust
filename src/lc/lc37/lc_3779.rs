// https://leetcode.com/problems/minimum-number-of-operations-to-have-distinct-elements/
// 3779. Minimum Number of Operations to Have Distinct Elements
pub struct Solution;
impl Solution {
    pub fn min_operations(nums: Vec<i32>) -> i32 {
        let mut p = std::collections::HashMap::new();
        let mut di = 0;
        for i in 0..nums.len() {
            let n = nums[i];
            if let Some(lp) = p.get(&n) {
                di = di.max(lp + 1);
            }
            p.insert(n, i);
        }
        (di as i32 + 2) / 3
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_operations() {
        assert_eq!(
            Solution::min_operations(vec![59, 91, 77, 98, 88, 61, 88, 5, 33, 86, 91, 23, 76, 41, 10, 60]),
            2
        );
        assert_eq!(Solution::min_operations(vec![3, 8, 3, 6, 5, 8]), 1);
        assert_eq!(Solution::min_operations(vec![2, 2]), 1);
        assert_eq!(Solution::min_operations(vec![4, 3, 5, 1, 2]), 0);
    }
}
