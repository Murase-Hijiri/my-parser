# my-parser
Parser program for newport log file and aerodiode log file (convert to csv)

# Compile
```
$ rustc newport-parser.rs -o newport-parser.exe
$ rustc aerodiode-parser.rs -o aerodiode-parser.exe
```
その後適当にPATHを通す（`C:\Users\ユーザ名\.local\bin`とか）

# How to use
```
$ newport-parser newport-input.txt newport-output.csv
$ aerodiode-parser aerodiode-input.txt aerodiode-output.txt
```
