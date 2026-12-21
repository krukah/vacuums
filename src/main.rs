use std::io::Write;
use vacuum::canvas::Canvas;
use vacuum::expression::Expression;

fn main() -> std::io::Result<()> {
    let mut stdout = std::io::stdout().lock();
    let exprs = Expression::all().take(0xF000).collect::<Vec<_>>();
    for expr in &exprs {
        writeln!(stdout, "{expr} -> {:>16}", expr.expectation().size())?;
    }
    Canvas::draw(exprs)
}
