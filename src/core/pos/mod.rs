mod bpos;
mod cpos;
mod rpos;
pub use bpos::BPos;
pub use cpos::CPos;
pub use rpos::RPos;

#[cfg(test)]
mod tests {
    use super::BPos;
    use super::CPos;
    use super::RPos;

    #[test]
    fn cpos_test() {
        let mut cpos = CPos::new(0, 0);
        cpos += CPos::new(1, 1);
        assert_eq!(cpos, CPos::new(1, 1));
        cpos += CPos::new(-2, -3) - CPos::new(-1, -1);
        assert_eq!(cpos, CPos::new(0, -1));
    }

    #[test]
    fn rpos_test() {
        let mut rpos = RPos::new(0, 0, 32);
        rpos += RPos::new(1, 1, 32);
        assert_eq!(rpos, RPos::new(1, 1, 32));
        rpos += RPos::new(-2, -3, 32) - RPos::new(-1, -1, 32);
        assert_eq!(rpos, RPos::new(0, -1, 32));
    }

    #[test]
    fn bpos_test() {
        let mut bpos = BPos::new(0, 0, 0);
        bpos += BPos::new(1, 1, 1);
        assert_eq!(bpos, BPos::new(1, 1, 1));
        bpos += BPos::new(-2, -3, -4) - BPos::new(-1, -1, -1);
        assert_eq!(bpos, BPos::new(0, -1, -2));
    }

    #[test]
    fn conversion_test() {
        let cpos = CPos::new(-1, 32);
        let bpos = cpos.to_bpos();
        assert_eq!(bpos, BPos::new(-16, 0, 512));
        let rpos = bpos.to_rpos(32);
        assert_eq!(rpos, RPos::new(-1, 1, 32));
        let cpos_converted = rpos.to_cpos();
        assert_eq!(cpos_converted, CPos::new(-32, 32));
    }
}
