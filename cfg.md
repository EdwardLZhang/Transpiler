```
program 		::= {statement}
statement 		::= "print" 	(expression | string) semicolon 
					| "if" 		comparison "then" {statement} "endif" 
					| "while" 	comparison "repeat" {statement} "endwhile" 
					| "label" 	identifier semicolon
					| "goto" 	identifier semicolon
					| "let" 	identifier "=" expression semicolon
					| "input" 	identifier semicolon
comparison 		::= expression (("==" | "!=" | ">" | ">=" | "<" | "<=") expression)+
expression 		::= term {( "-" | "+" ) term}
term 			::= unary {( "/" | "*" ) unary}
unary 			::= ["+" | "-"] primary
primary 		::= integer | identifier

- Grammar Notation Notes:
- {}'s mean we can have 0 or more (e.g. we can have 0 or more statements in a program)
- ()+ mean we can have 1 or more
- | means 'or'
- [] means one or the other (e.g. ["+" | "-"] means plus or minus)
```

All credit for the CFG and the associated assignment goes to Professors Mike Shah and Lin Zhong from Yale University.
