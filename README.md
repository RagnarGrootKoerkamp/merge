# Merge!

This is a super simple 3-way merge tool based on edit-distance.
It does not detect conflicts, but works well when two parties modified the same
file in different places.
Unlike `git merge`, this works at the level of characters. Thus, multiple
independent changes in one line are not a problem.

``` sh
cargo run -r -- base left right > merged
```
where `base` is the common ancestor of `left` and `right`.

For example,

```
<<<<<<< LEFT
Here is some GREAT sample text.
And more.
This is an added sentce.
||||||| BASE
Here is some sample text.
And some more (to be deleted).
=======
Here is some sample text. // AND A COMMENT
And some more (to be deleted).
>>>>>>> RIGHT
```
becomes
```
Here is some GREAT sample text. // AND A COMMENT
And more.
This is an added sentce.
```



## Algorithm
We compute an alignment between `base` and `left`, and an alignment between
`base` and `right`. Then we try to apply the diff `base -> right` to `left`.
For example, when `right` adds `S` at position `i` in `base`, we use the
alignment between `base` and `left` to find the position `j` in `left`
corresponding to `i` in base, and then insert `S` there.

Deletions in `base -> right` somewhat work, but seem to still have issues.
