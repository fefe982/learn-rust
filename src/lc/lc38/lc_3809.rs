// https://leetcode.com/problems/best-reachable-tower/
// 3809. Best Reachable Tower
pub struct Solution;
impl Solution {
    pub fn best_tower(towers: Vec<Vec<i32>>, center: Vec<i32>, radius: i32) -> Vec<i32> {
        let mut best = vec![-1, -1];
        let mut max = -1;
        for tower in towers {
            let dist = (tower[0] - center[0]).abs() + (tower[1] - center[1]).abs();
            if dist <= radius {
                if tower[2] > max || (tower[2] == max && (tower[0], tower[1]) < (best[0], best[1])) {
                    best = vec![tower[0], tower[1]];
                    max = tower[2];
                }
            }
        }
        best
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn best_tower() {
        assert_eq!(
            Solution::best_tower(vec_vec![[1, 2, 5], [2, 1, 7], [3, 1, 9]], vec![1, 1], 2),
            vec![3, 1]
        );
        assert_eq!(
            Solution::best_tower(vec_vec![[1, 3, 4], [2, 2, 4], [4, 4, 7]], vec![0, 0], 5),
            vec![1, 3]
        );
        assert_eq!(
            Solution::best_tower(vec_vec![[5, 6, 8], [0, 3, 5]], vec![1, 2], 1),
            vec![-1, -1]
        );
    }
}
