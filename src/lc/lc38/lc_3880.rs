// https://leetcode.com/problems/minimum-absolute-difference-between-two-values/
// 3880. Minimum Absolute Difference Between Two Values
pub struct Solution;
impl Solution {
    pub fn min_absolute_difference(nums: Vec<i32>) -> i32 {
        let mut min = i32::MAX;
        let mut l1 = 0;
        let mut l2 = 0;
        for (n, i) in nums.into_iter().zip(1..) {
            if n == 1 {
                if l2 != 0 {
                    min = min.min(i - l2);
                }
                l1 = i;
            } else if n == 2 {
                if l1 != 0 {
                    min = min.min(i - l1);
                }
                l2 = i;
            }
        }
        if min == i32::MAX {
            -1
        } else {
            min
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_absolute_difference() {
        assert_eq!(Solution::min_absolute_difference(vec![1, 0, 0, 2, 0, 1]), 2);
        assert_eq!(Solution::min_absolute_difference(vec![1, 0, 1, 0]), -1);
    }
}
