<<<<<<< HEAD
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
=======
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
>>>>>>> a759fd2 (0.1.0 TEST)
}