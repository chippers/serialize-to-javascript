use serialize_to_javascript::{Options, Template};

#[derive(Template)]
pub struct Foo<'a> {
    foo1: &'a str,
    foo2: usize,
    #[raw]
    foo3: &'static str,
}

#[test]
fn renders_escaped_line_terminators() {
    let foo = Foo {
        foo1: "a'b\u{2028}c\u{2029}d",
        foo2: 7,
        foo3: "console.log('ok')",
    };
    let rendered = foo
        .render(
            "__TEMPLATE_foo1__;__TEMPLATE_foo2__;__RAW_foo3__",
            &Options::default(),
        )
        .unwrap()
        .into_string();

    assert_eq!(
        rendered,
        r#"JSON.parse('"a\'b\u2028c\u2029d"');JSON.parse('7');console.log('ok')"#
    );
}
