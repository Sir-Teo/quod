# Pictures

For everybody who has a photo that is too large, too dark or lies on its side, or who needs a code that a telephone can read. A picture stays on your device: nothing of it is sent anywhere.

## Open one

Drop a picture on the page, paste it, or choose it with **Open a file**. Then say `this picture`, or use its name.

The page takes every kind that your browser can show, such as JPEG and WebP. At the terminal it has to be PNG or BMP. To try things out there is always one picture:

```ask
show the example picture
```

- ImageOpen
- ExampleImage
- Image

## Its size

```ask
size of the example picture
```

```ask
aspect ratio of 1920x1080
```

- ImageDimensions
- ImageFacts
- AspectRatio
- PixelValue

## Resize, cut and turn

```ask
resize the example picture to 160 wide
```

```ask
crop the example picture to a square
```

```ask
rotate the example picture by 90 degrees
```

Without a direction a picture is turned to the right, as a photo program does it. In a formula a positive angle turns to the left: that is the habit in mathematics.

- ImageResize
- ImageCrop
- ImageSquare
- ImageTake
- ImageRotate
- ImageReflect
- ImagePad

Below a drawn picture **Save PNG** keeps it as a file. A very large picture is drawn with fewer points, and then the file has fewer too; `Export["photo.png", ...]` writes all of them.

## Light and colours

```ask
make the example picture grey
```

```ask
main colours of the example picture
```

- ImageGrayscale
- ImageBrighten
- ImageDarken
- ImageContrast
- ImageSaturate
- ImageAdjust
- ImageSepia
- ColorNegate
- DominantColors
- ImageHistogram

`ImageData[picture]` gives the numbers from 0, black, to 1, white. `ImageData[picture, "Byte"]` gives them from 0 to 255, as files keep them; earlier versions did that without being asked.

The numbers in a picture are not amounts of light: 128 is much less than half as bright as 255. These functions calculate with the numbers as they stand, as most programs do.

## Blur, sharpen and edges

```ask
blur the example picture
```

```ask
find the edges in the example picture
```

- Blur
- Sharpen
- MedianFilter
- ImagePixelate
- EdgeDetect
- ImageConvolve

Pixelating or blurring a face or a number does not hide it safely. Cover it with a plain colour instead.

## Count what is there

```quod
ImageObjectCount[Image[{{0, 0, 0, 0, 0}, {0, 1, 0, 1, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 0}}]]
```

This works where dark things lie on a light ground or the other way round, apart from each other. Coins that touch are counted as one.

- ImageObjectCount
- ImageObjects
- MorphologicalComponents
- Binarize

## QR codes and bar codes

```ask
qr code for "hello"
```

```ask
qr code for wifi "MySSID" with password "MyPassW0rd"
```

```ask
barcode for 4006381333931
```

- QRCode
- WiFiCode
- Barcode
- BarcodeRecognize

Codes are read as well: open a photo of one and ask `read the qr code in this picture`. The answer shows what stands in it and opens nothing.

## Not there yet

- Reading words in a picture, and saying what it shows.
- Cutting out a person or a thing, and finding faces.
- JPEG files at the terminal, and saving as JPEG.
- Pictures made of lines, and films.
