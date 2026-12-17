use crate::*;

capabilities! { pub Flags: u8 { A = 1, B = 2, C = 4 } }

#[test]
fn nested_expressions() {
    let expr = capability_expr!(and(all(Flags::A), or(all(Flags::B), not(any(Flags::C)))));
    for bits in 0..8 {
        let available = Flags::from_bits(bits).unwrap();
        assert_eq!(available.bits(), bits);
        assert_eq!(available.count(), bits.count_ones());
        assert_eq!(available.is_empty(), bits == 0);
        assert_eq!(available.contains(Flags::A), bits & 1 != 0);
        assert_eq!(available.intersects(Flags::C), bits & 4 != 0);
        assert_eq!(
            expr.matches(available),
            bits & 1 != 0 && (bits & 2 != 0 || bits & 4 == 0)
        );
    }
    assert!(Expression::And(&[]).matches(Flags::empty()));
    assert!(!Expression::Or(&[]).matches(Flags::ALL));
    assert!(!Expression::Any(Flags::empty()).matches(Flags::ALL));
}

#[test]
fn static_matches_agree_with_tree() {
    let expr = capability_expr!(and(all(Flags::A), or(all(Flags::B), not(any(Flags::C)))));
    for bits in 0..8 {
        let available = Flags::from_bits(bits).unwrap();
        assert_eq!(
            capability_matches!(available; and(all(Flags::A), or(all(Flags::B), not(any(Flags::C))))),
            expr.matches(available)
        );
    }
}

#[test]
fn prepared_matches_tree() {
    let expr = capability_expr!(and(all(Flags::A), or(all(Flags::B), not(any(Flags::C)))));
    let prepared = PreparedExpression::new(&expr, [Flags::A, Flags::B, Flags::C]).unwrap();
    for bits in 0..8 {
        let available = Flags::from_bits(bits).unwrap();
        assert_eq!(prepared.matches(available), Some(expr.matches(available)));
    }
    assert!(PreparedExpression::new(&expr, [Flags::A, Flags::A]).is_none());
    assert!(PreparedExpression::new(&expr, [Flags::empty()]).is_none());
    assert!(PreparedExpression::new(&expr, [Flags::A; 7]).is_none());
    let partial = PreparedExpression::new(&expr, [Flags::A]).unwrap();
    assert_eq!(partial.matches(Flags::B), None);
    let grouped = PreparedExpression::new(&expr, [Flags::A | Flags::B]).unwrap();
    assert_eq!(grouped.matches(Flags::A), None);
}
