use std::io::Write;
use vacuum::canvas::Canvas;
use vacuum::expression::Expression;

fn main() -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    Canvas::draw(
        Expression::all()
            .take(0xF000)
            .map(|expr| (expr, expr.expectation().size()))
            .inspect(|(expr, value)| writeln!(stdout, "{expr} -> {value:>16}").expect("stdout"))
            .map(|(expr, _)| expr),
    )
}
