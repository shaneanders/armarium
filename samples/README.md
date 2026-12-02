# Sample books

`books/` holds a few public domain EPUBs for manual testing. `just try` imports them into a fresh scratch Library by default. Automated tests don't use them; they build their fixtures in code (`core/src/fixtures.rs`).

## Where they come from

Every book is an unmodified download from [Standard Ebooks](https://standardebooks.org). Standard Ebooks [dedicates the entirety of each ebook file](https://standardebooks.org/about/standard-ebooks-and-the-public-domain), including its markup and cover art, to the public domain under the [CC0 1.0 Universal Public Domain Dedication](https://creativecommons.org/publicdomain/zero/1.0/). The texts and the paintings their covers are adapted from are themselves in the public domain.

Each book's colophon and its "Uncopyright" page, both inside the EPUB, give its full credits. Standard Ebooks and the volunteers named there produced these editions. Armarium isn't affiliated with Standard Ebooks or endorsed by them. Their name and logo appear in the books only because the files are unchanged.

## Public domain everywhere, not only in the U.S.

Standard Ebooks only checks that a work is in the public domain in the United States. For these samples we also required that every person whose work the book contains died in 1925 or earlier. That covers the authors, cover artists, and anyone else whose work the book's metadata credits. Standard Ebooks' own producers and transcribers are the exception: they're modern volunteers, and Standard Ebooks dedicates their work to the public domain through CC0. The longest copyright term in any country is life plus 100 years, counted to the end of a calendar year (Mexico). Under that term, work by someone who died in 1925 entered the public domain on 1 January 2026. No book is a translation, and none contains an introduction or illustrations by anyone other than its author.

| File | Book | Author (died) | Cover painting (artist, died) | Text based on | Exercises |
| --- | --- | --- | --- | --- | --- |
| `emily-bronte_wuthering-heights.epub` | *Wuthering Heights* (1847) | Emily Brontë (1848) | *Edith Villiers* (1862), George Frederic Watts (1904) | Project Gutenberg transcription by David Price, 1996 | Accented author (search "bronte"); collections that are reading lists, not series |
| `h-rider-haggard_king-solomons-mines.epub` | *King Solomon's Mines* (1885) | H. Rider Haggard (1925) | *The Snake Charmer* (1907), Henri Rousseau (1910) | Project Gutenberg transcription by John Bickers, Dagny and Al Haines, 2000 | Series (Allan Quatermain, 1); an inline map drawn by the author |
| `h-rider-haggard_allan-quatermain.epub` | *Allan Quatermain* (1887) | H. Rider Haggard (1925) | *Zulu Man* (1893), Antonio Zeno Shindler (1899) | Project Gutenberg transcription by Ng E-Ching, David Widger and Distributed Proofreaders, 1996 | Series (Allan Quatermain, 2) |
| `l-frank-baum_the-wonderful-wizard-of-oz.epub` | *The Wonderful Wizard of Oz* (1900) | L. Frank Baum (1919) | *Heroic Landscape with Rainbow* (1824), Joseph Anton Koch (1839) | Project Gutenberg transcription by Distributed Proofreaders, 1993 | Series (Oz, 1); U.S. English |
| `robert-louis-stevenson_the-strange-case-of-dr-jekyll-and-mr-hyde.epub` | *The Strange Case of Dr. Jekyll and Mr. Hyde* (1886) | Robert Louis Stevenson (1894) | *Double Portrait of Marées and Lenbach* (1863), Hans von Marées (1887) | Project Gutenberg transcription by David Widger, 2008 | A short book, quick to convert and send |

The death years were checked against Wikidata. The cover and title pages also use the League Spartan and Sorts Mill Goudy typefaces, by The League of Moveable Type, but only as rendered images. No font files are embedded.

## Exact files

Each file was downloaded on 2026-12-03 from `https://standardebooks.org/ebooks/<author>/<title>`, where `<author>` and `<title>` are the two parts of its file name, without the `.epub`, either side of the first `_`. The revision is the Standard Ebooks source revision named in the book's colophon.

| File | Revision | SHA-256 |
| --- | --- | --- |
| `emily-bronte_wuthering-heights.epub` | ef27e87 | `f4ff0910de5d52a858b3a8b4b7d643761689b8baaa747ca71c35df3a87f3c253` |
| `h-rider-haggard_king-solomons-mines.epub` | 998a928 | `9a3efa78f280750bf4dd840c9ae2a868865076db09a663588c85edb13024e818` |
| `h-rider-haggard_allan-quatermain.epub` | 8eb460a | `bfab25be5f84a11e52f02c1f0c3b54dc79edc74875ba921e95d1340087a8d9ff` |
| `l-frank-baum_the-wonderful-wizard-of-oz.epub` | d32d587 | `745fc230b9e1d255a98f8034d90d68ecf78c0983c5cfd06e21ef104d3dd10a82` |
| `robert-louis-stevenson_the-strange-case-of-dr-jekyll-and-mr-hyde.epub` | 5f08816 | `8f08fac8cb5990c9836a4bf11bdaca544cebd68988c53f6a84d25c9ab6afd07b` |

## Adding a book

Add a book only if it meets all of these:

- It's an unmodified Standard Ebooks download, or comes from another source that dedicates the whole file to the public domain.
- Every person whose work it contains has been dead long enough that the work is out of copyright everywhere. That means everyone named in the OPF's `dc:creator` and `dc:contributor` entries: authors, translators, writers of introductions, illustrators and cover artists. You can skip Standard Ebooks' own producers and transcribers, and the typeface designers. Copyright terms end on 31 December, and the longest is life plus 100 years, so in year *Y* each of them must have died in *Y* − 101 or earlier. If anyone's identity or death year is uncertain, leave the book out.
- It's based on a transcription of the original book, not on a modern scholarly edition, which can carry rights of its own.

Then add it to both tables above.
