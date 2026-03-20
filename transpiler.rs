use std::env;
use std::fs;
use std::io;
use std::collections::HashSet;

#[derive(Clone)]
enum Type
{
    PRINT, //print
    IF, //if
    THEN, //then
    ENDIF, //end
    WHILE, //while
    REPEAT, //repeat
    ENDWHILE, //endwhile
    LABEL, //label
    GOTO, //goto
    LET, //let
    ASSIGN, //=
    INPUT, //input
    EQ, //==
    NEQ, // !=
    GT, //>
    GE, //>=
    LT, //<
    LE, //<=
    MINUS, //-
    PLUS, //+
    DIVIDE, // /
    TIMES, //*
    INT(u32), //integer
    IDENT(String), //identifier
    STR(String), //string
    SEMI, //semicolon
}

enum State
{
    WHITESPACE, //in whitespace or at the start
    WORD(usize), //in an identifier or keyword; payload is index of start
    OP(char), //inside an operator; payload is the first part of the operator
    DSTR(usize), //inside a double quoted string; payload is the location of the start dquote
    //unary operators are not really handled and return to WHITESPACE
}

fn typeToDisplay(t: Type) -> String
{
    match t
    {
        Type::PRINT => "PRINT".to_string(),
        Type::IF => "IF".to_string(),
        Type::THEN => "THEN".to_string(),
        Type::ENDIF => "ENDIF".to_string(),
        Type::WHILE => "WHILE".to_string(),
        Type::REPEAT => "REPEAT".to_string(),
        Type::ENDWHILE => "ENDWHILE".to_string(),
        Type::LABEL => "LABEL".to_string(),
        Type::GOTO => "GOTO".to_string(),
        Type::LET => "LET".to_string(),
        Type::ASSIGN => "ASSIGN".to_string(),
        Type::INPUT => "INPUT".to_string(),
        Type::EQ => "EQ".to_string(),
        Type::NEQ => "NEQ".to_string(),
        Type::GT => "GT".to_string(),
        Type::GE => "GE".to_string(),
        Type::LT => "LT".to_string(),
        Type::LE => "LE".to_string(),
        Type::MINUS => "MINUS".to_string(),
        Type::PLUS => "PLUS".to_string(),
        Type::DIVIDE => "DIVIDE".to_string(),
        Type::TIMES => "TIMES".to_string(),
        Type::INT(i) => format!("INT{}", i),
        Type::IDENT(i) => format!("IDENT{}", i),
        Type::STR(s) => format!("\"{}\"", s),
        Type::SEMI => ";".to_string(),
    }
}

fn main() -> Result<(), String>
{
    let args: Vec<String> = env::args().collect();
    if args.len() < 2
    {
        return Err("Not enough command line arguments".to_string());
    }
    let filename: &str = &args[1];
    let prog: String = match fs::read_to_string(&filename) {
        std::result::Result::Ok(s) => s,
        _ => return Err("Invalid file path".to_string()),
    };

    let tokens: Vec<Type> = tokenize(prog)?;
    // this part is for testing the tokenizer
    // for tok in &tokens
    // {
    //     println!("{}", typeToDisplay(tok.clone()));
    // }

    // println!("{}", p_program(&tokens));

    let code: String = match p_program(&tokens) 
    {
        Ok(s) => s,
        Err(s) => return Err(s),
    };

    match fs::write(&format!("{}.c", filename), &code)
    {
        Ok(()) => (),
        _ => return Err("write error".to_string()),
    };

    Ok(())
}

fn tokenize(prog: String) -> Result<Vec<Type>, &'static str>
{
    let mut state: State = State::WHITESPACE;
    let mut index: usize = 0;
    let mut ch: char = '\0';
    let len = prog.chars().count();

    let mut tokens: Vec<Type> = Vec::new();

    while index < len
    {
        ch = match prog.chars().nth(index)
        {
            Some(c) => c,
            None => '\0',
        };
        match state
        {
            State::WHITESPACE => {
                if ch.is_whitespace()
                {
                    state = State::WHITESPACE; //unnecessary but idk how to do break statements
                }
                else if ch == '"'
                {
                    state = State::DSTR(index);
                }
                else if isOpChar(ch)
                {
                    state = State::OP(ch)
                }
                else 
                {
                    let unary: Option<Type> = getUnaryType(ch);
                    match unary
                    {
                        Some(t) => tokens.push(t),
                        None => state = State::WORD(index),
                    };
                }
            },
            State::WORD(start) => {
                if ch.is_whitespace()
                {
                    let word: String = substring(&prog, start, index);
                    let wordtype: Option<Type> = getKWType(&word);
                    match wordtype
                    {
                        Some(t) => {
                            tokens.push(t);
                            state = State::WHITESPACE;
                        },
                        None => {
                            tokens.push(Type::IDENT(word));
                            state = State::WHITESPACE;
                        },
                    };
                }
                else if ch == '"'
                {
                    let word: String = substring(&prog, start, index);
                    let wordtype: Option<Type> = getKWType(&word);
                    match wordtype
                    {
                        Some(t) => {
                            tokens.push(t);
                            state = State::DSTR(index);
                        },
                        None => {
                            tokens.push(Type::IDENT(word));
                            state = State::DSTR(index);
                        },
                    };
                }
                else if isOpChar(ch)
                {
                    let word: String = substring(&prog, start, index);
                    let wordtype: Option<Type> = getKWType(&word);
                    match wordtype
                    {
                        Some(t) => {
                            tokens.push(t);
                            state = State::OP(ch);
                        },
                        None => {
                            tokens.push(Type::IDENT(word));
                            state = State::OP(ch);
                        },
                    };
                }
                else 
                {
                    let unary: Option<Type> = getUnaryType(ch);
                    match unary
                    {
                        Some(t) => {
                            let word: String = substring(&prog, start, index);
                            let wordtype: Option<Type> = getKWType(&word);
                            match wordtype
                            {
                                Some(tp) => {
                                    tokens.push(tp);
                                },
                                None => {
                                    tokens.push(Type::IDENT(word));
                                },
                            };
                            state = State::WHITESPACE;
                            tokens.push(t);
                        },
                        None => {},
                    };
                }
            },
            State::OP(first) =>
            {
                if ch.is_whitespace()
                {
                    match getUnaryType(first)
                    {
                        Some(t) => tokens.push(t),
                        None => return Result::Err("Unary type not found"),
                    };
                    state = State::WHITESPACE;
                }
                else if ch == '"'
                {
                    match getUnaryType(first)
                    {
                        Some(t) => tokens.push(t),
                        None => return Result::Err("Unary type not found"),
                    };
                    state = State::DSTR(index);
                }
                else if ch == '='
                {
                    match getDoubletType(first)
                    {
                        Some(t) => tokens.push(t),
                        None => return Result::Err("Doublet type not found"),
                    };
                    state = State::WHITESPACE;
                }
                else
                {
                    match getUnaryType(first)
                    {
                        Some(t) => tokens.push(t),
                        None => return Result::Err("Unary Comp type not found"),
                    };
                    state = State::WHITESPACE;
                }
            },
            State::DSTR(start) => {
                if ch == '"'
                {
                    tokens.push(Type::STR(substring(&prog, start + 1, index)));
                    state = State::WHITESPACE;
                }
            },
        };
        index += 1;
    }
    return Ok(tokens);
}

/*
    Parse functions per nonterminal take in the start token and return either
    the index of the token AFTER the last token in the nonterminal or an error
*/

// this handles the "program" nonterminal and always starts from 0
fn p_program(tokens: &Vec<Type>) -> Result<String, String>
{
    let mut index: usize = 0;
    let len: usize = tokens.len();

    let mut code: String = String::new();
    let mut symbols: HashSet<String> = HashSet::new();

    code.push_str("#include <stdio.h>\n#include <stdlib.h>\n\nchar read_buffer[256];\n\nint main()\n{\n");

    while index < len
    {
        index = match p_statement(tokens, index, &mut code, &mut symbols) {
            Ok(i) => i,
            Err(s) => {
                // println!("{}", s);
                return Err(s);
            },
        };
    }

    code.push_str("\nreturn 0;\n}\n");
    return Ok(code);
}

fn p_statement(tokens: &Vec<Type>, start: usize, code: &mut String, symbols: &mut HashSet<String>) -> Result<usize, String>
{
    let len: usize = tokens.len();
    if start < len
    {
        match tokens[start]
        {
            Type::PRINT => {
                let mut index: usize = start + 1;
                let mut print_code: String = String::new();
                print_code.push_str("\nprintf(\"%");

                let mut print_expr_code: String = String::new();
                print_expr_code.push_str("d\\n\", ");

                match p_expression(tokens, index, &mut print_expr_code)
                {
                    Ok(i) => {
                        index = i;
                        if index < len
                        {
                            match tokens[index]
                            {
                                Type::SEMI => {
                                    print_expr_code.push_str(");\n");
                                    print_code.push_str(&print_expr_code);
                                    code.push_str(&print_code);
                                    return Ok(index + 1);
                                },
                                _ => (),
                            };
                        }
                        else
                        {
                            return Err("print: missing semicolon".to_string());
                        }
                    },
                    Err(s) => (),
                };
                match &tokens[index]
                {
                    Type::STR(s) => {
                        index += 1;
                        if index < len
                        {
                            match tokens[index]
                            {
                                Type::SEMI => {
                                    print_code.push_str(&format!("s\\n\", \"{}\");\n", s));
                                    code.push_str(&print_code);
                                    return Ok(index + 1);
                                },
                                _ => return Err("print: missing semicolon".to_string()),
                            };
                        }
                    },
                    // Type::INT(i) => {
                    //     index += 1;
                    //     if index < len
                    //     {
                    //         match tokens[index]
                    //         {
                    //             Type::SEMI => {
                    //                 print_code.push_str(&format!("d\\n\", \"{}\");\n", i));
                    //                 code.push_str(&print_code);
                    //                 return Ok(index + 1);
                    //             },
                    //             _ => return Err("print: missing semicolon".to_string()),
                    //         };
                    //     }
                    // },
                    _ => return Err("print: invalid argument".to_string()),
                };
            },
            Type::IF => {
                let mut index: usize = start;
                index += 1;

                let mut if_code: String = String::new();
                if_code.push_str("\nif (");

                match p_comparison(tokens, index, &mut if_code)
                {
                    Ok(i) => {
                        index = i;
                        if index < len
                        {
                            match tokens[index]
                            {
                                Type::THEN => {
                                    if_code.push_str(")\n{\n");
                                    index += 1;
                                    let mut old_index = index;
                                    loop
                                    {
                                        index = match p_statement(tokens, index, &mut if_code, symbols)
                                        {
                                            Ok(i) => i,
                                            Err(s) => index,
                                        };
                                        if index == old_index 
                                        {
                                            break;
                                        }
                                        old_index = index;
                                    }
                                    if index >= len
                                    {
                                        return Err("if: no endif found".to_string());
                                    }
                                    match tokens[index]
                                    {
                                        Type::ENDIF => {
                                            if_code.push_str("\n}\n");
                                            code.push_str(&if_code);
                                            return Ok(index + 1);
                                        },
                                        // _ => return Err("if: no endif found after statement(s)".to_string()),
                                        _ => return Err(format!("if: no endif found after statement(s); token {}", index)),
                                    };
                                }
                                _ => return Err("if: no then found after conditional".to_string()),
                            };
                        }
                        else
                        {
                            return Err("if: no then found after conditional".to_string());
                        }
                    },
                    _ => return Err("if: no conditional found".to_string()),
                };
            },
            Type::WHILE => {
                let mut index: usize = start + 1;
                let mut while_code: String = String::new();
                while_code.push_str("\nwhile (");
                if index >= len
                {
                    return Err("while: no comparison found".to_string());
                }
                index = match p_comparison(tokens, index, &mut while_code)
                {
                    Ok(i) => i,
                    Err(s) => return Err("while: no comparison found".to_string()),
                };
                while_code.push_str(")\n");
                if index >= len
                {
                    return Err("while: no repeat statement found".to_string());
                }
                match tokens[index]
                {
                    Type::REPEAT => index += 1,
                    _ => return Err("while: no repeat statement found".to_string()),
                };
                while_code.push_str("{\n");
                let mut old_index: usize = index;
                loop
                {
                    index = match p_statement(tokens, index, &mut while_code, symbols)
                    {
                        Ok(i) => i,
                        Err(s) => index,
                    };
                    if index == old_index
                    {
                        break;
                    }
                    old_index = index;
                }
                if index >= len
                {
                    return Err("while: no endwhile found".to_string());
                }
                match tokens[index]
                {
                    Type::ENDWHILE => {
                        while_code.push_str("\n}\n");
                        code.push_str(&while_code);
                        return Ok(index + 1);
                    },
                    _ => return Err("while: no endwhile found".to_string()),
                };
            },
            Type::LABEL => {
                let mut index: usize = start + 1;
                let mut label_code: String = String::new();

                if index >= len
                {
                    return Err("label: no identifier found".to_string());
                }
                match &tokens[index]
                {
                    Type::IDENT(s) => {
                        index += 1;
                        label_code.push_str(&format!("\n{}", s));
                    },
                    _ => return Err("label: no identifier found".to_string()),
                };
                if index >= len
                {
                    return Err("label: no semicolon found".to_string());
                }
                match tokens[index]
                {
                    Type::SEMI => {
                        label_code.push_str(":\n");
                        code.push_str(&label_code);
                        return Ok(index + 1);
                    },
                    _ => return Err("label: no semicolon found".to_string()),
                };
            },
            Type::GOTO => {
                let mut index: usize = start + 1;
                let mut goto_code: String = String::new();
                goto_code.push_str("\ngoto ");
                if index >= len
                {
                    return Err("goto: no identifier found".to_string());
                }
                match &tokens[index]
                {
                    Type::IDENT(s) => {
                        index += 1;
                        goto_code.push_str(&format!("{}", s));
                    },
                    _ => return Err("goto: no identifier found".to_string()),
                };
                if index >= len
                {
                    return Err("goto: no semicolon found".to_string());
                }
                match tokens[index]
                {
                    Type::SEMI => {
                        goto_code.push_str(";\n");
                        code.push_str(&goto_code);
                        return Ok(index + 1);
                    },
                    _ => return Err("goto: no semicolon found".to_string()),
                };
            },
            Type::LET => {
                let mut index: usize = start + 1;
                let mut let_code: String = String::new();
                let_code.push_str("\n");
                if index >= len
                {
                    return Err("let: no identifier found".to_string());
                }
                match &tokens[index]
                {
                    Type::IDENT(s) => {
                        if !symbols.contains(s.as_str())
                        {
                            let_code.push_str("int ");
                            symbols.insert(s.to_string());
                        }
                        index += 1;
                        let_code.push_str(&format!("{} ", s));
                    },
                    _ => return Err("let: no identifier found".to_string()),
                };
                if index >= len
                {
                    return Err("let: no assignment operator found".to_string());
                }
                match tokens[index]
                {
                    Type::ASSIGN => {
                        index += 1;
                        let_code.push_str("= ");
                    },
                    _ => return Err("let: no assignment operator found".to_string()),
                };
                index = match p_expression(tokens, index, &mut let_code)
                {
                    Ok(i) => i,
                    Err(s) => return Err("let: no expression found".to_string()),
                };
                if index > len
                {
                    return Err("let: no semicolon found".to_string());
                }
                match tokens[index]
                {
                    Type::SEMI => {
                        let_code.push_str(";\n");
                        code.push_str(&let_code);
                        return Ok(index + 1);
                    },
                    _ => return Err("let: no semicolon found".to_string()),
                };
            },
            Type::INPUT => {
                let mut index: usize = start + 1;
                let mut input_code: String = String::new();
                input_code.push_str("\nfgets(read_buffer, 256, stdin);");
                if index >= len
                {
                    return Err("input: no identifier found".to_string());
                }
                match &tokens[index]
                {
                    Type::IDENT(s) => {
                        index += 1;
                        input_code.push_str(&format!("\n{} = atoi(read_buffer);", s));
                    },
                    _ => return Err("input: no identifier found".to_string()),
                };
                if index >= len
                {
                    return Err("input: no semicolon found".to_string());
                }
                match tokens[index]
                {
                    Type::SEMI => {
                        input_code.push_str("\n");
                        code.push_str(&input_code);
                        return Ok(index + 1);
                    },
                    _ => return Err("input: no semicolon found".to_string()),
                };
            },
            _ => return Err("statement: invalid start token".to_string()),
        };
    }
    return Ok(start);
}

fn p_comparison(tokens: &Vec<Type>, start: usize, code: &mut String) -> Result<usize, String>
{
    let mut index: usize = start;
    let mut comp_code: String = String::new();
    let len: usize = tokens.len();
    index = match p_expression(tokens, index, &mut comp_code)
    {
        Ok(i) => i,
        Err(s) => return Err("comparison: no left expression found".to_string()),
    };
    if index >= len
    {
        return Err("comparison: no comparison operator found".to_string());
    }
    index = match tokens[index]
    {
        Type::EQ => {
            comp_code.push_str(" == ");
            index + 1
        },
        Type::NEQ => {
            comp_code.push_str(" != ");
            index + 1
        },
        Type::GT => {
            comp_code.push_str(" > ");
            index + 1
        },
        Type::GE => {
            comp_code.push_str(" >= ");
            index + 1
        },
        Type::LT => {
            comp_code.push_str(" < ");
            index + 1
        },
        Type::LE => {
            comp_code.push_str(" <= ");
            index + 1
        },
        _ => return Err("comparison: no comparison operator found".to_string()),
    };
    index = match p_expression(tokens, index, &mut comp_code)
    {
        Ok(i) => i,
        Err(s) => return Err("comparison: no right expression found".to_string()),
    };
    loop
    {
        if index >= len
        {
            break;
        }
        match tokens[index]
        {
            Type::EQ => {
                comp_code.push_str(" == ");
                index + 1
            },
            Type::NEQ => {
                comp_code.push_str(" != ");
                index + 1
            },
            Type::GT => {
                comp_code.push_str(" > ");
                index + 1
            },
            Type::GE => {
                comp_code.push_str(" >= ");
                index + 1
            },
            Type::LT => {
                comp_code.push_str(" < ");
                index + 1
            },
            Type::LE => {
                comp_code.push_str(" <= ");
                index + 1
            },
            _ => break,
        };
        index = match p_expression(tokens, index, &mut comp_code)
        {
            Ok(i) => i,
            Err(s) => return Err("comparison: no right expression found".to_string()),
        };
    }
    code.push_str(&comp_code);
    return Ok(index);
}

fn p_expression(tokens: &Vec<Type>, start: usize, code: &mut String) -> Result<usize, String>
{
    let mut index: usize = start;
    let mut expr_code: String = String::new();
    let len: usize = tokens.len();
    index = match p_term(tokens, index, &mut expr_code)
    {
        Ok(i) => i,
        Err(s) => return Err("expression: no left term found".to_string()),
    };
    loop
    {
        if index >= len
        {
            break;
        }
        match tokens[index]
        {
            Type::PLUS => {
                expr_code.push_str(" + ");
                index += 1
            },
            Type::MINUS => {
                expr_code.push_str(" - ");
                index += 1
            },
            _ => break,
        };
        index = match p_term(tokens, index, &mut expr_code)
        {
            Ok(i) => i,
            Err(s) => return Err("expression: no right expression found".to_string()),
        };
    }
    code.push_str(&expr_code);
    return Ok(index);
}

fn p_term(tokens: &Vec<Type>, start: usize, code: &mut String) -> Result<usize, String>
{
    let mut index: usize = start;
    let mut term_code: String = String::new();
    let len: usize = tokens.len();
    index = match p_unary(tokens, index, &mut term_code)
    {
        Ok(i) => i,
        Err(s) => return Err("term: no left unary found".to_string()),
    };
    loop
    {
        if index >= len
        {
            break;
        }
        match tokens[index]
        {
            Type::DIVIDE => {
                term_code.push_str(" / ");
                index += 1
            },
            Type::TIMES => {
                term_code.push_str(" * ");
                index += 1
            },
            _ => break,
        };
        index = match p_unary(tokens, index, &mut term_code)
        {
            Ok(i) => i,
            Err(s) => return Err("term: no right unary found".to_string()),
        };
    }
    code.push_str(&term_code);
    return Ok(index);
}

fn p_unary(tokens: &Vec<Type>, start: usize, code: &mut String) -> Result<usize, String>
{
    let mut index: usize = start;
    let mut unary_code: String = String::new();
    let len: usize = tokens.len();
    if index > len
    {
        return Err("unary: no primary found".to_string());
    }
    index = match tokens[index]
    {
        Type::PLUS => {
            unary_code.push_str("+");
            index + 1
        },
        Type::MINUS => {
            unary_code.push_str("-");
            index + 1
        },
        _ => index,
    };
    if index >= len
    {
        return Err("unary: no primary found".to_string());
    }
    index = match &tokens[index]
    {
        Type::INT(i) => {
            unary_code.push_str(&format!("{}", i));
            code.push_str(&unary_code);
            return Ok(index + 1);
        },
        Type::IDENT(s) => {
            unary_code.push_str(&format!("{}", s));
            code.push_str(&unary_code);
            return Ok(index + 1);
        },
        _ => return Err("unary: no primary found".to_string()),
    };
}

fn isOpChar(ch: char) -> bool
{
    if ch == '=' || ch == '!' || ch == '<' || ch == '>'
    {
        return true;
    }
    return false;
}

fn getUnaryType(ch: char) -> Option<Type>
{
    // if ch == '+' || ch == '-' || ch == '/' || ch == '*' || ch == ';'
    // {
    //     return Option;
    // }
    match ch
    {
        '+' => Some(Type::PLUS),
        '-' => Some(Type::MINUS),
        '/' => Some(Type::DIVIDE),
        '*' => Some(Type::TIMES),
        ';' => Some(Type::SEMI),
        '=' => Some(Type::ASSIGN),
        '<' => Some(Type::LT),
        '>' => Some(Type::GT),
        _ => None,
    }
}

fn substring(string: &String, start: usize, end: usize) -> String
{
    string.chars().skip(start).take(end - start).collect()
}

fn getKWType(word: &str) -> Option<Type>
{
    match wordToInt(word) 
    {
        Some(i) => return Some(Type::INT(i)),
        None => (),
    }
    match word
    {
        "print" => Some(Type::PRINT),
        "if" => Some(Type::IF),
        "then" => Some(Type::THEN),
        "endif" => Some(Type::ENDIF),
        "let" => Some(Type::LET),
        "input" => Some(Type::INPUT),
        "while" => Some(Type::WHILE),
        "repeat" => Some(Type::REPEAT),
        "endwhile" => Some(Type::ENDWHILE),
        "goto" => Some(Type::GOTO),
        "label" => Some(Type::LABEL),
        _ => None,
    }
}

fn getDoubletType(first: char) -> Option<Type>
{
    match first
    {
        '=' => Some(Type::EQ),
        '!' => Some(Type::NEQ),
        '<' => Some(Type::LE),
        '>' => Some(Type::GE),
        _ => None,
    }
}

fn wordToInt(word: &str) -> Option<u32>
{
    let mut num: u32 = 0;
    for ch in word.chars()
    {
        let dig: u32 = match ch.to_digit(10) {
            Some(val) => val,
            None => return None,
        };
        num = 10 * num + dig;
    }
    Some(num) 
}
