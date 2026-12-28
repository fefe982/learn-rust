// https://leetcode.com/problems/direction-assignments-with-exactly-k-visible-people/
// 3881. Direction Assignments with Exactly K Visible People
pub struct Solution;
impl Solution {
    fn div(mut a: i64, mut b: i64) -> i64 {
        const MOD: i64 = 1000000007;
        while a % b != 0 {
            let t = MOD / b;
            b = b * (t + 1) % MOD;
            a = a * (t + 1) % MOD;
        }
        a / b
    }
    pub fn count_visible_people(n: i32, _pos: i32, k: i32) -> i32 {
        let nn = n as i64 - 1;
        const MOD: i64 = 1000000007;
        let mut k = k as i64;
        if nn - k < k {
            k = nn - k;
        }
        let mut c = 1;
        let mut d = 1;
        for i in 1..=k {
            c = c * (nn - i + 1) % MOD;
            d = d * i % MOD;
        }
        (Self::div(c, d) * 2 % MOD) as i32
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_visible_people() {
        assert_eq!(Solution::count_visible_people(3, 1, 0), 2);
        assert_eq!(Solution::count_visible_people(3, 2, 1), 4);
        assert_eq!(Solution::count_visible_people(1, 0, 0), 2);
    }
}
