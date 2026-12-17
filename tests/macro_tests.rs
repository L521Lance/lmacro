#[test]
fn lmat_test() {
    use lmacro::lmat;

    //Basic string Test
    assert_eq!(lmat!("Some string"), "Some string");

    //Expression Test
    let a: i32 = 1234;
    assert_eq!(lmat!("value of a: '$(a)'"), "value of a: '1234'");

    //Format Test
    let a: i32 = 1234;
    assert_eq!(lmat!("a in hex: '${:X}(a)'"), "a in hex: '4D2'");

    //Advanced Expression Test
    struct Foo {
        inner: i32
    }
    let a = Foo{inner: 1234};
    assert_eq!(lmat!("a.inner: '$(a.inner)'"), "a.inner: '1234'");

    //Escaping Escape Test
    assert_eq!(lmat!("$$"), "$");

    //Custom escape Test
    let a: i32 = 1234;
    assert_eq!(lmat!("ESCAPE(a)", "ESCAPE"), "1234");
}
#[test]
fn lcat_test() {
    use lmacro::lcat;
    assert_eq!(lcat!("ESC(1+1)","ESC(1+2)","ESC(1+3)" $"ESC"), "234");
}
#[test]
fn utf32_test() {
    use lmacro::utf32;
    assert_eq!(utf32!("AβC"), ['A', 'β', 'C']);
}