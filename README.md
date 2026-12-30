# **NOTES**
- this project is NOT finnished yet
- currently only support
    - headers
    - paragraph
    - bold
    - italic
    - links

# **world worst markdown to html body**
for example:
```markdown
# header1
## header2
### header3
**bold** *italic* [link](https://github.com)
```
after compilation:
```html
<h1>header1</h1>
<h2>header2<h2>
<h3>header3<h3>
<strong>bold</strong> <em>italic</em> <a href="https://github.com">link</a>
```
*(linebreaks are not present after compiled, they're here for visual illustration purpose in this case)*