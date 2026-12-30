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
**bold** *italic* [link](https://github.com/James-dothing/markdown-compiler)
https://github.com/James-dothing/markdown-compiler
```
after compilation:
```html
<h1>header1</h1>
<h2>header2<h2>
<h3>header3<h3>
<p>
    <strong>bold</strong>
    <em>italic</em>
    <a href="https://github.com/James-dothing/markdown-compiler">link</a>
</p>
<p>
    <a href="https://github.com/James-dothing/markdown-compiler">https://github.com/James-dothing/markdown-compiler</a>
<p>
```
*(linebreaks and tabs are not present after compiled, they're here for visual illustration purpose in this case)*