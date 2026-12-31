// https://leetcode.com/problems/find-the-degree-of-each-vertex/
// 3898. Find the Degree of Each Vertex
pub struct Solution;
impl Solution {
    pub fn find_degrees(matrix: Vec<Vec<i32>>) -> Vec<i32> {
        let n = matrix.len();
        let mut res = vec![0; n];
        for i in 0..n - 1 {
            for j in i + 1..n {
                if matrix[i][j] == 1 {
                    res[i] += 1;
                    res[j] += 1;
                }
            }
        }
        res
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn find_degrees() {
        assert_eq!(
            Solution::find_degrees(vec_vec![[0, 1, 1], [1, 0, 1], [1, 1, 0]]),
            vec![2, 2, 2]
        );
        assert_eq!(
            Solution::find_degrees(vec_vec![[0, 1, 0], [1, 0, 0], [0, 0, 0]]),
            vec![1, 1, 0]
        );
        assert_eq!(Solution::find_degrees(vec_vec![[0]]), vec![0]);
    }
}
