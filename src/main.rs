use hcl::eval::{Context, Evaluate};

fn main() {
    for source in ["18446744073709551615 + 1", "4611686018427387904 * 4", "5 % 0"] {
        let body = hcl::parse(&format!("x = {source}")).unwrap();
        let expr = body.attributes().next().unwrap().expr().clone();
        println!("{source} = {:?}", expr.evaluate(&Context::new()));
    }
}
