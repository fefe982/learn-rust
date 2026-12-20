// https://leetcode.com/problems/check-digitorial-permutation/
// 3848. Check Digitorial Permutation
pub struct Solution;
impl Solution {
    pub fn is_digitorial_permutation(n: i32) -> bool {
        let perm = vec![1, 1, 2, 6, 24, 120, 720, 5040, 40320, 362880];
        let mut sum = 0;
        let mut c = vec![0; 10];
        let mut n = n;
        let mut cc = 0;
        while n > 0 {
            let d = (n % 10) as usize;
            sum += perm[d];
            c[d] += 1;
            n /= 10;
            cc += 1;
        }
        while sum > 0 {
            let d = (sum % 10) as usize;
            if c[d] == 0 || cc == 0 {
                return false;
            }
            c[d] -= 1;
            sum /= 10;
            cc -= 1;
        }
        cc == 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn is_digitorial_permutation() {
        assert_eq!(Solution::is_digitorial_permutation(145), true);
        assert_eq!(Solution::is_digitorial_permutation(10), false);
    }
}
