// https://leetcode.com/problems/minimum-capacity-box/
// 3861. Minimum Capacity Box
pub struct Solution;
impl Solution {
    pub fn minimum_index(capacity: Vec<i32>, item_size: i32) -> i32 {
        let mut r = -1;
        let mut min = i32::MAX;
        for (c, i) in capacity.into_iter().zip(0..) {
            if c >= item_size && c < min {
                min = c;
                r = i;
            }
        }
        r
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimum_index() {
        assert_eq!(Solution::minimum_index(vec![1, 5, 3, 7], 3), 2);
        assert_eq!(Solution::minimum_index(vec![3, 5, 4, 3], 2), 0);
        assert_eq!(Solution::minimum_index(vec![4], 5), -1);
    }
}
