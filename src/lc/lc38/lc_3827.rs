// https://leetcode.com/problems/count-monobit-integers/
// 3827. Count Monobit Integers
pub struct Solution;
impl Solution {
    pub fn count_monobit(n: i32) -> i32 {
        i32::BITS as i32 - (n+1).leading_zeros() as i32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_monobit() {
        assert_eq!(Solution::count_monobit(1), 2);
        assert_eq!(Solution::count_monobit(4), 3);
    }
}