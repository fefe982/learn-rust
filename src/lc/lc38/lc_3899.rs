// https://leetcode.com/problems/angles-of-a-triangle/
// 3899. Angles of a Triangle
pub struct Solution;
impl Solution {
    pub fn internal_angles(sides: Vec<i32>) -> Vec<f64> {
        let mut sides = sides;
        sides.sort_unstable();
        if sides[0] <= 0 || i64::from(sides[0]) + i64::from(sides[1]) <= i64::from(sides[2]) {
            return vec![];
        }

        (0..3)
            .map(|i| {
                let opposite = f64::from(sides[i]);
                let adjacent_a = f64::from(sides[(i + 1) % 3]);
                let adjacent_b = f64::from(sides[(i + 2) % 3]);
                let cosine = ((adjacent_a * adjacent_a + adjacent_b * adjacent_b - opposite * opposite)
                    / (2.0 * adjacent_a * adjacent_b))
                    .clamp(-1.0, 1.0);
                cosine.acos().to_degrees()
            })
            .collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use assert_approx_eq::assert_approx_eq;

    fn assert_approx_eq_vec(actual: Vec<f64>, expected: Vec<f64>, epsilon: f64) {
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected.iter()) {
            assert_approx_eq!(*actual, *expected, epsilon);
        }
    }

    #[test]
    fn internal_angles() {
        assert_approx_eq_vec(
            Solution::internal_angles(vec![3, 4, 5]),
            vec![36.86990, 53.13010, 90.00000],
            1e-5,
        );
        assert_approx_eq_vec(Solution::internal_angles(vec![2, 4, 2]), vec![], 1e-5);
    }
}
