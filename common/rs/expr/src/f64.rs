use super::{Coeff, Num};

impl Coeff for f64 {
    fn is_zero(&self) -> bool {
        self.abs() < 1e-6
    }

    fn is_one(&self) -> bool {
        (self - 1.0).abs() < 1e-6
    }

    fn is_eq(&self, other: &Self) -> bool {
        (self - other).abs() < 1e-6
    }
}

impl Num<f64> for f64 {
    fn is_eq(&self, other: &Self) -> bool {
        (self - other).abs() < 1e-6
    }
}

#[cfg(test)]
mod tests {
    use crate::Expr;

    #[test]
    fn test_simple() {
        let mut a = Expr::<_, _, _, 2>::new(&[("x", 1.0f64), ("y", 1.0)], 1.0f64);
        let b = Expr::new(&[("x", 1.0), ("y", -1.0)], 3.0);

        let r = a.clone() + b;
        assert_eq!(r, Expr::new(&[("x", 2.0)], 4.0));

        let r = r / 2.0;
        assert_eq!(r, Expr::new(&[("x", 1.0)], 2.0));

        assert_eq!(r.solution(), Some(("x", 2.0)));

        a.set("x", 2.0);
        assert_eq!(a.solution(), Some(("y", -1.0)));
    }
}
