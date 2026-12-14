use crate::render;
use std::collections::HashMap;

#[test]
fn renders_conditional_greeting() {
    let variables = HashMap::from([
        ("name".to_string(), "World".to_string()),
        ("show_greeting".to_string(), "true".to_string()),
    ]);

    let input = "{% if show_greeting %}Hello {{name}}!{% endif %}";
    assert_eq!(render(input, &variables, None).unwrap(), "Hello World!");
}

#[test]
fn renders_include_with_argument() {
    let includes = HashMap::from([("test".to_string(), "Hello {{ name }}!".to_string())]);
    let variables = HashMap::from([("name".to_string(), "World".to_string())]);

    let input = "{% render test.liquid name:\"World\" %}";
    assert_eq!(
        render(input, &variables, Some(&includes)).unwrap(),
        "Hello World!"
    );
}

#[test]
fn applies_plus_filter_to_loop_index() {
    let variables = HashMap::from([
        ("lines.0".to_string(), "alpha".to_string()),
        ("lines.1".to_string(), "beta".to_string()),
    ]);

    let input = "{% for line in lines %}{{ forloop.index | plus: 20 }} {{ line }}\n{% endfor %}";
    assert_eq!(
        render(input, &variables, None).unwrap(),
        "21 alpha\n22 beta\n"
    );
}

#[test]
fn trims_loop_opening_newline() {
    let variables = HashMap::from([
        ("lines.0".to_string(), "alpha".to_string()),
        ("lines.1".to_string(), "beta".to_string()),
    ]);

    let input = "{% for line in lines -%}\n{{ forloop.index | plus: 20 }} {{ line }}\n{% endfor %}";
    assert_eq!(
        render(input, &variables, None).unwrap(),
        "21 alpha\n22 beta\n"
    );
}

#[test]
fn trims_variable_whitespace() {
    let variables = HashMap::from([("name".to_string(), "World".to_string())]);

    let input = "Hello {{- name -}}\n!";
    assert_eq!(render(input, &variables, None).unwrap(), "HelloWorld!");
}

#[test]
fn assigns_modulo_in_loop() {
    let variables = HashMap::from([
        ("items.0.name".to_string(), "A".to_string()),
        ("items.1.name".to_string(), "B".to_string()),
        ("items.2.name".to_string(), "C".to_string()),
    ]);

    let input = "{% for item in items %}{% assign row_mod = forloop.index | modulo: 2 %}<div class=\"row {% if row_mod == 0 %}row--reverse{% endif %}\">{{ item.name }}</div>{% endfor %}";
    assert_eq!(
        render(input, &variables, None).unwrap(),
        "<div class=\"row \">A</div><div class=\"row row--reverse\">B</div><div class=\"row \">C</div>"
    );
}
