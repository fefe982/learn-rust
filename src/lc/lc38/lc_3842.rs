// https://leetcode.com/problems/toggle-light-bulbs/
// 3842. Toggle Light Bulbs
pub struct Solution;
impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut v = vec![false; 101];
        for b in bulbs {
            v[b as usize] = !v[b as usize];
        }
        let mut res = vec![];
        for i in 1..=100 {
            if v[i] {
                res.push(i as i32);
            }
        }
        res
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn toggle_light_bulbs() {
        assert_eq!(Solution::toggle_light_bulbs(vec![10, 30, 20, 10]), vec![20, 30]);
        assert_eq!(Solution::toggle_light_bulbs(vec![100, 100]), vec![]);
    }
}
