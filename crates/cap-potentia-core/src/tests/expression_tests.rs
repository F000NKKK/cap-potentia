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

capabilities! {
    pub Wide: u8 { A = 1, B = 2, C = 4, D = 8, E = 16, F = 32 }
}

#[test]
fn prepared_full_table() {
    let expression = capability_expr!(or(
        all(Wide::A | Wide::F),
        and(any(Wide::B | Wide::D), not(any(Wide::C | Wide::E)))
    ));
    let prepared = PreparedExpression::new(
        &expression,
        [Wide::F, Wide::B, Wide::D, Wide::A, Wide::E, Wide::C],
    )
    .unwrap();
    for bits in 0..64 {
        let available = Wide::from_bits(bits).unwrap();
        assert_eq!(available.bits(), bits);
        assert_eq!(available.is_empty(), bits == 0);
        assert_eq!(available.count(), bits.count_ones());
        let expected = available.contains(Wide::A | Wide::F)
            || (available.intersects(Wide::B | Wide::D)
                && !available.intersects(Wide::C | Wide::E));
        assert_eq!(expression.matches(available), expected);
        assert_eq!(prepared.matches(available), Some(expected));
    }
    let empty = PreparedExpression::new(&Expression::All(Wide::empty()), []).unwrap();
    assert_eq!(empty.matches(Wide::empty()), Some(true));
    assert_eq!(empty.matches(Wide::A), None);
}
