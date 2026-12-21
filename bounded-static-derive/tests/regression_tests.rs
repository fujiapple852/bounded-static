#[test]
fn test_absolute_paths() {
    #[derive(::bounded_static::ToStatic)]
    struct Foo<T: ::bounded_static::IntoBoundedStatic + ::bounded_static::ToBoundedStatic> {
        inner: T,
    }

    ensure_static(::bounded_static::IntoBoundedStatic::into_static(Foo {
        inner: "test",
    }));
}

fn ensure_static<S: 'static>(s: S) {
    drop(s);
}
