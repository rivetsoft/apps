### rivet-doc: PDFs, comic books and pictures as pages, for Rivet Reader (crates/rivet-doc). English is the source.

## Why a document couldn't be opened, shown under "NAME couldn't be opened" in Rivet Reader. $error is the system's reason.

error-no-file = There is no such file.
error-not-pdf = It isn't a PDF, or it is damaged.
# PDFium is the library that reads PDFs; $error is its own reason, in English.
error-pdfium = PDFium couldn't read it ({ $error }).
error-no-pages = There are no pages in it.
# A comic book is unpacked to a cache folder first; this is when that fails.
error-no-room = There's no room to open it ({ $error }).
# The pages of a comic book archive.
error-unpack = The pages couldn't be taken out ({ $error }).
# A comic book archive with no pictures.
error-no-pictures = There are no pictures in it.
error-no-page = There's no such page.
error-read = It couldn't be read ({ $error }).
# A page that is a picture.
error-picture = The picture couldn't be read ({ $error }).

## The helper program that reads documents for Rivet Reader, apart from its window.

# Why a document couldn't be opened: the helper wouldn't start. $error is the system's reason, in English.
error-helper-start = The part of Reader that reads documents couldn't start ({ $error }).
# Shown under "NAME couldn't be opened" when reading the document ended the helper.
error-helper-stopped = Reading it stopped Reader's document reader. The file may be damaged.
# The same, when a page took more than a minute and was given up on.
error-helper-slow = A page took more than a minute to read, so Reader gave up on it.
