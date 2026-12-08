use super::{Coeff, Num};

impl Coeff for i128 {
    fn is_zero(&self) -> bool {
        *self == 0
    }

    fn is_one(&self) -> bool {
        *self == 1
    }

    fn is_eq(&self, other: &Self) -> bool {
        self == other
    }
}

impl Num<i128> for i128 {
    fn is_eq(&self, other: &Self) -> bool {
        self == other
    }
}

#[cfg(test)]
mod tests {
    use crate::Expr;

    #[test]
    fn test_simple() {
        let mut a = Expr::<_, _, _, 2>::new(&[("x", 1i128), ("y", 1)], 1i128);
        let b = Expr::new(&[("x", 1), ("y", -1)], 3);

        let r = a.clone() + b;
        assert_eq!(r, Expr::new(&[("x", 2)], 4));

        let r = r / 2;
        assert_eq!(r, Expr::new(&[("x", 1)], 2));

        assert_eq!(r.solution(), Some(("x", 2)));

        a.set("x", 2);
        assert_eq!(a.solution(), Some(("y", -1)));
    }
}
