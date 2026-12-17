use crate::*;

capabilities! { pub Flags: u8 { A = 1, B = 2, C = 4 } }

#[test]
fn exhaustive_contexts() {
    for supported in 0..8 {
        for ready in 0..8 {
            for authorized in 0..8 {
                let result = Availability::new(
                    Flags::from_bits(supported).unwrap(),
                    Flags::from_bits(ready).unwrap(),
                    Flags::from_bits(authorized).unwrap(),
                );
                if (ready | authorized) & !supported != 0 {
                    let error = result.unwrap_err();
                    assert_eq!(error.unsupported_ready.bits(), ready & !supported);
                    assert_eq!(error.unsupported_authorized.bits(), authorized & !supported);
                    continue;
                }
                let context = result.unwrap();
                assert_eq!(context.supported().bits(), supported);
                assert_eq!(context.ready().bits(), ready);
                assert_eq!(context.authorized().bits(), authorized);
                let executable = context.executable();
                assert_eq!(executable.is_empty(), ready & authorized == 0);
                assert_eq!(executable.count(), (ready & authorized).count_ones());
                assert_eq!(executable.contains(Flags::A), ready & authorized & 1 != 0);
                assert_eq!(executable.intersects(Flags::C), ready & authorized & 4 != 0);
                for requested in 0..8 {
                    let result = context.require(Flags::from_bits(requested).unwrap());
                    if requested & !(ready & authorized) == 0 {
                        assert!(result.is_ok());
                    } else {
                        let error = result.unwrap_err();
                        assert_eq!(error.unsupported.bits(), requested & !supported);
                        assert_eq!(error.not_ready.bits(), requested & supported & !ready);
                        assert_eq!(
                            error.unauthorized.bits(),
                            requested & supported & !authorized
                        );
                    }
                }
            }
        }
    }
    assert_eq!(Flags::A | Flags::B | Flags::C, Flags::ALL);
}
