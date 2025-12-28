mod parser;
use crate::parser::traits::parse_ctx::TokenReader;

fn main() {
    // let token_metadata = tokens::TokenMetaData {
    //     line: 5, // e.g., line number 5
    //     st: 10,  // start position 10
    //     en: 15,  // end position 15
    // };

    let mut l = parser::lexer::Lexer::new("2+2");

    let mut p = parser::readers::SlurpFileReader::new("2+2*3");
    let mut p_ctx = p.get_ctx();
    let mut rule = parser::rules::binexp::BinExp{};

    let ast = rule.parse(&mut p_ctx, parser::rules::binexp::OperatorPrecedence::Lowest);

    println!("{:?}", l.get_all());
    println!("{:?}", ast);
}
