# Project Title
BT STRING UTILS

## Description
Simple string utility to split and return parts of the string.

## Usage
```
let content_first = get_first_ocurrance("First:Second:Third",":");
let content = get_first_of_split("First:Second:Third",":");
```

## Version History
* 0.1.0
    * Initial Release
* 0.2.0
    * Add a function to find the value of a given key in a Vector of Strings with the form "key=value"
    * Breaking change: Change the name of the function due to a typo. get_first_occurrance
* 0.2.1
    * Add remove_char function to remove a character from the beginning or end of the string
* 0.2.2
    * Breaking change: Add Enum remove_location (Begin or End) for remove_char
* 0.2.3
    * Add a function to generate a random string of size n (generate_url_safe_string).
* 0.2.4 
    * Update dependencies. Add a function to find whole-word matches
* 0.2.5
    * Update dependencies.
* 0.2.6
    * Add function remove first n characters from a &str
* 0.2.7
    * Add function split_upto_n_by_word to evenly split a string into n groups by words
* 0.2.8
    * Function split_upto_n_by_word split now using also punctuation marks and whitespace that separate words are at the beginning of a group
* 0.2.9
    * Add function to remove Tags and the content between tags   
* 0.2.10
    * Add functions to count words and paragraphs.  
* 0.2.11
    * Add functions that splits a given string into multiple chunks of n bytes
* 0.2.12
    * Update dependencies. New functions word_diff_count, remove_whitespace and replace_whitespace
* 0.2.13
    * New functions initials_uppercase to extract initials from a String
* 0.3.0
    * Breaking changes due to refactoring (finder, cleanser, splitter, analyzer). Update dependencies. Add function to get the first n chars.
* 0.4.0
    * Breaking change due to refactoring. Moving function find_value_by_key from splitter to finder
* 0.4.1
    * Add function get_last_n_chars from a str.
* 0.4.2
    * Minor changes to improve performance and code clarity. 
* 0.4.3
    *  Update dependency    
* 0.4.4
    *  Update dependency  
* 0.4.5
    *  Added the function normalize to remove all non-alphanumeric characters and convert to lowercase.   
* 0.4.6
    *  Added the function to remove repetitive whitespaces and a function to clean a string line by line. 

## License
GPL-3.0-only