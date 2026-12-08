// https://leetcode.com/problems/minimum-operations-to-reach-target-array/
// 3810. Minimum Operations to Reach Target Array
pub struct Solution;
impl Solution {
    pub fn min_operations(nums: Vec<i32>, target: Vec<i32>) -> i32 {
        let mut s = std::collections::HashSet::new();
        for (n, t) in nums.into_iter().zip(target.into_iter()) {
            if n != t {
                s.insert(n);
            }
        }
        s.len() as i32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_operations() {
        assert_eq!(Solution::min_operations(vec![1, 2, 3], vec![2, 1, 3]), 2);
        assert_eq!(Solution::min_operations(vec![4, 1, 4], vec![5, 1, 4]), 1);
        assert_eq!(Solution::min_operations(vec![7, 3, 7], vec![5, 5, 9]), 2);
    }
}
