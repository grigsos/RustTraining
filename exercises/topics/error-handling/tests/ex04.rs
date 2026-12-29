use error_handling::ex04::*;

#[test]
fn knows_the_prices() {
    assert_eq!(price_of("cola"), Some(150), "cola costs 150");
    assert_eq!(price_of("tea"), None, "there is no tea");
}

#[test]
fn gives_change() {
    assert_eq!(buy("crisps", "120"), Ok(20), "120 - 100");
    assert_eq!(buy("cola", "150"), Ok(0), "exact money is enough");
}

#[test]
fn unknown_item_comes_first() {
    assert_eq!(
        buy("tea", "abc"),
        Err(VendError::UnknownItem("tea".to_string())),
        "check the item before the amount"
    );
}

#[test]
fn bad_amount() {
    assert_eq!(
        buy("cola", "abc"),
        Err(VendError::BadAmount("abc".to_string())),
        "keep the original text in the error"
    );
}

#[test]
fn not_enough_money() {
    assert_eq!(
        buy("chocolate", "100"),
        Err(VendError::NotEnoughMoney { missing: 20 }),
        "missing = price - paid"
    );
}

#[test]
fn explains_each_error() {
    let unknown = VendError::UnknownItem("tea".to_string());
    assert_eq!(explain(&unknown), "we do not sell tea", "unknown item");
    let bad = VendError::BadAmount("abc".to_string());
    assert_eq!(explain(&bad), "'abc' is not an amount", "bad amount");
    let short = VendError::NotEnoughMoney { missing: 30 };
    assert_eq!(explain(&short), "insert 30 more cents", "not enough");
}
