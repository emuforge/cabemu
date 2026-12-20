//! The formulas that a netlist gives for some parts: fitted curves of oscillators, and functions of
//! voltages.

/// A formula of the voltages `A0`, `A1`, ...
#[derive(Clone, Debug)]
pub enum Expr {
    /// A number.
    Num(f64),
    /// An input.
    Arg(usize),
    /// A sum, difference, product or quotient.
    Op(u8, Box<[Expr; 2]>),
    /// The greater or the smaller of two.
    Pick(bool, Box<[Expr; 2]>),
    /// The second when the first is above 0, else the third.
    If(Box<[Expr; 3]>),
}

impl Expr {
    /// Reads `text`.
    ///
    /// # Errors
    /// When it is not a formula.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut p = Parser { text: text.as_bytes(), at: 0 };
        let e = p.compare().ok_or_else(|| format!("formula '{text}'"))?;
        if p.at == text.len() { Ok(e) } else { Err(format!("formula '{text}' at {}", p.at)) }
    }

    /// Its value for `args`.
    pub fn eval(&self, args: &[f64]) -> f64 {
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

    /// One more than the number of its highest input.
    pub fn inputs(&self) -> usize {
        match self {
            Self::Num(_) => 0,
            Self::Arg(i) => i + 1,
            Self::Op(_, e) | Self::Pick(_, e) => e[0].inputs().max(e[1].inputs()),
            Self::If(e) => e.iter().map(Self::inputs).max().unwrap_or(0),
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

    fn chain(&mut self, ops: &[u8], part: fn(&mut Self) -> Option<Expr>) -> Option<Expr> {
        let mut e = part(self)?;
        while ops.contains(&self.next()) && self.next() != 0 {
            let op = self.next();
            self.at += 1;
            e = Expr::Op(op, Box::new([e, part(self)?]));
        }
        Some(e)
    }

    fn compare(&mut self) -> Option<Expr> {
        self.chain(b"<>", Self::sum)
    }

    fn sum(&mut self) -> Option<Expr> {
        self.chain(b"+-", Self::product)
    }

    fn product(&mut self) -> Option<Expr> {
        self.chain(b"*/", Self::atom)
    }

    fn atom(&mut self) -> Option<Expr> {
        match self.next() {
            b'(' => {
                self.at += 1;
                let e = self.compare()?;
                self.take(b')')?;
                Some(e)
            }
            b'-' => {
                self.at += 1;
                Some(Expr::Op(b'-', Box::new([Expr::Num(0.0), self.atom()?])))
            }
            b'A' => {
                self.at += 1;
                let d = self.next();
                self.at += 1;
                d.is_ascii_digit().then(|| Expr::Arg(usize::from(d - b'0')))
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
                    b"max" => Expr::Pick(true, Box::new([a, b])),
                    b"min" => Expr::Pick(false, Box::new([a, b])),
                    b"if" => {
                        self.take(b',')?;
                        Expr::If(Box::new([a, b, self.compare()?]))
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
                std::str::from_utf8(&self.text[from..self.at]).ok()?.parse().ok().map(Expr::Num)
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
}
