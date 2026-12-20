//! The formulas that a netlist gives for some parts: fitted curves of oscillators, and functions of
//! voltages.

/// A formula of the voltages `A0`, `A1`, ..., as the steps of a stack machine.
#[derive(Clone, Debug)]
pub struct Expr {
    steps: Vec<Step>,
}

/// One step: a value pushed, or the last ones taken for their result.
#[derive(Clone, Copy, Debug)]
enum Step {
    Num(f64),
    Arg(usize),
    Op(u8),
    Pick(bool),
    /// The second when the first is above 0, else the third.
    If,
}

/// The most values a formula keeps at once.
const DEPTH: usize = 16;

/// A formula as it is read.
#[derive(Clone, Debug)]
enum Tree {
    /// A number.
    Num(f64),
    /// An input.
    Arg(usize),
    /// A sum, difference, product or quotient.
    Op(u8, Box<[Tree; 2]>),
    /// The greater or the smaller of two.
    Pick(bool, Box<[Tree; 2]>),
    /// The second when the first is above 0, else the third.
    If(Box<[Tree; 3]>),
}

impl Expr {
    /// Reads `text`.
    ///
    /// # Errors
    /// When it is not a formula, or one too deep.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut p = Parser { text: text.as_bytes(), at: 0 };
        let e = p.compare().ok_or_else(|| format!("formula '{text}'"))?;
        if p.at != text.len() {
            return Err(format!("formula '{text}' at {}", p.at));
        }
        let mut steps = Vec::new();
        let depth = e.lay(&mut steps, 0);
        if depth > DEPTH {
            return Err(format!("formula '{text}' needs {depth} places"));
        }
        Ok(Self { steps })
    }

    /// Its value for `args`.
    #[inline]
    pub fn eval(&self, args: &[f64]) -> f64 {
        let mut stack = [0.0; DEPTH];
        let mut top = 0;
        for step in &self.steps {
            let value = match *step {
                Step::Num(v) => v,
                Step::Arg(i) => args.get(i).copied().unwrap_or(0.0),
                Step::Op(op) => {
                    top -= 2;
                    let (a, b) = (stack[top], stack[top + 1]);
                    match op {
                        b'+' => a + b,
                        b'-' => a - b,
                        b'*' => a * b,
                        b'/' => a / b,
                        b'<' => f64::from(u8::from(a < b)),
                        _ => f64::from(u8::from(a > b)),
                    }
                }
                Step::Pick(greater) => {
                    top -= 2;
                    let (a, b) = (stack[top], stack[top + 1]);
                    if greater { a.max(b) } else { a.min(b) }
                }
                Step::If => {
                    top -= 3;
                    stack[top + if stack[top] > 0.0 { 1 } else { 2 }]
                }
            };
            stack[top] = value;
            top += 1;
        }
        stack[0]
    }

    /// One more than the number of its highest input.
    pub fn inputs(&self) -> usize {
        self.steps.iter().map(|s| if let Step::Arg(i) = s { i + 1 } else { 0 }).max().unwrap_or(0)
    }
}

impl Tree {
    /// Adds its steps; gives the most places they take, with `below` taken already.
    fn lay(&self, steps: &mut Vec<Step>, below: usize) -> usize {
        let parts: (&[Tree], Step) = match self {
            Self::Num(v) => (&[], Step::Num(*v)),
            Self::Arg(i) => (&[], Step::Arg(*i)),
            Self::Op(op, e) => (&e[..], Step::Op(*op)),
            Self::Pick(greater, e) => (&e[..], Step::Pick(*greater)),
            Self::If(e) => (&e[..], Step::If),
        };
        let most = parts.0.iter().enumerate().map(|(i, e)| e.lay(steps, below + i)).max();
        steps.push(parts.1);
        most.unwrap_or(below + 1)
    }
}

#[cfg(test)]
impl Tree {
    /// Its value for `args`, worked out as it is read.
    fn eval(&self, args: &[f64]) -> f64 {
        match self {
            Self::Num(v) => *v,
            Self::Arg(i) => args.get(*i).copied().unwrap_or(0.0),
            Self::Op(op, e) => {
                let (a, b) = (e[0].eval(args), e[1].eval(args));
                match op {
                    b'+' => a + b,
                    b'-' => a - b,
                    b'*' => a * b,
                    b'/' => a / b,
                    b'<' => f64::from(u8::from(a < b)),
                    _ => f64::from(u8::from(a > b)),
                }
            }
            Self::Pick(greater, e) => {
                let (a, b) = (e[0].eval(args), e[1].eval(args));
                if *greater { a.max(b) } else { a.min(b) }
            }
            Self::If(e) => e[if e[0].eval(args) > 0.0 { 1 } else { 2 }].eval(args),
        }
    }
}

struct Parser<'a> {
    text: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    fn next(&self) -> u8 {
        self.text.get(self.at).copied().unwrap_or(0)
    }

    fn take(&mut self, c: u8) -> Option<()> {
        (self.next() == c).then(|| self.at += 1)
    }

    fn chain(&mut self, ops: &[u8], part: fn(&mut Self) -> Option<Tree>) -> Option<Tree> {
        let mut e = part(self)?;
        while ops.contains(&self.next()) && self.next() != 0 {
            let op = self.next();
            self.at += 1;
            e = Tree::Op(op, Box::new([e, part(self)?]));
        }
        Some(e)
    }

    fn compare(&mut self) -> Option<Tree> {
        self.chain(b"<>", Self::sum)
    }

    fn sum(&mut self) -> Option<Tree> {
        self.chain(b"+-", Self::product)
    }

    fn product(&mut self) -> Option<Tree> {
        self.chain(b"*/", Self::atom)
    }

    fn atom(&mut self) -> Option<Tree> {
        match self.next() {
            b'(' => {
                self.at += 1;
                let e = self.compare()?;
                self.take(b')')?;
                Some(e)
            }
            b'-' => {
                self.at += 1;
                Some(Tree::Op(b'-', Box::new([Tree::Num(0.0), self.atom()?])))
            }
            b'A' => {
                self.at += 1;
                let d = self.next();
                self.at += 1;
                d.is_ascii_digit().then(|| Tree::Arg(usize::from(d - b'0')))
            }
            c if c.is_ascii_alphabetic() => {
                let from = self.at;
                while self.next().is_ascii_alphabetic() {
                    self.at += 1;
                }
                let name = &self.text[from..self.at];
                self.take(b'(')?;
                let a = self.compare()?;
                self.take(b',')?;
                let b = self.compare()?;
                let e = match name {
                    b"max" => Tree::Pick(true, Box::new([a, b])),
                    b"min" => Tree::Pick(false, Box::new([a, b])),
                    b"if" => {
                        self.take(b',')?;
                        Tree::If(Box::new([a, b, self.compare()?]))
                    }
                    _ => return None,
                };
                self.take(b')')?;
                Some(e)
            }
            _ => {
                let from = self.at;
                while self.next().is_ascii_digit() || self.next() == b'.' {
                    self.at += 1;
                }
                std::str::from_utf8(&self.text[from..self.at]).ok()?.parse().ok().map(Tree::Num)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_are_read_with_the_usual_precedence() {
        let at = |t: &str, a: &[f64]| Expr::parse(t).unwrap().eval(a);
        assert_eq!(at("1+2*3-4/2", &[]), 5.0);
        assert_eq!(at("max(0.1,min(5,(2*A0*A0)-(3*A1)+1))", &[1.0, 0.5]), 1.5);
        assert_eq!(at("if(A0>2.5,-A1,(0.5-A1)*if(A0<1,1,-1))", &[2.0, 3.0]), 2.5);
        assert_eq!(Expr::parse("A0+(A1-7.5)/150").unwrap().inputs(), 2);
        assert!(Expr::parse("A0+").is_err());
        assert!(Expr::parse("sin(A0,1)").is_err());
    }

    #[test]
    fn a_formula_comes_to_what_it_does_as_it_is_read() {
        for text in [
            "max(0.000001,min(0.1,(0.0000152345*A0*A0*A0)-(0.0000278973*A0*A0)+(0.000132881*A0)-0.00000173354))",
            "if(A0>2.5,-A1,(0.5-A1)*if(A0<1,1,-1))",
            "A0+(A1-7.5)/150",
        ] {
            let mut p = Parser { text: text.as_bytes(), at: 0 };
            let tree = p.compare().unwrap();
            let expr = Expr::parse(text).unwrap();
            for i in 0..200 {
                let args = [f64::from(i) * 0.05 - 2.0, 3.0 - f64::from(i) * 0.031];
                assert_eq!(
                    expr.eval(&args).to_bits(),
                    tree.eval(&args).to_bits(),
                    "{text} {args:?}"
                );
            }
        }
    }
}
