# Rebuild the original WebDeck icon with Windows PowerShell or PowerShell 7.
Add-Type -AssemblyName System.Drawing
$path = Join-Path $PSScriptRoot 'app.ico'
$w = [IO.BinaryWriter]::new([IO.File]::Create($path))
$sizes = @(16,20,24,32,40,48,64,96,128,256)
$w.Write([uint16]0); $w.Write([uint16]1); $w.Write([uint16]$sizes.Count)
$offset = 6+16*$sizes.Count
$blobs = @()
foreach ($size in $sizes) {
    $bmp = [Drawing.Bitmap]::new(512,512)
    $g = [Drawing.Graphics]::FromImage($bmp)
    $g.SmoothingMode = 'AntiAlias'
    $g.ScaleTransform(2,2)
    function New-CornerPath($x,$y,$width,$height,$r) {
        $p = [Drawing.Drawing2D.GraphicsPath]::new()
        $p.AddArc($x,$y,$r,$r,180,90)
        $p.AddArc($x+$width-$r,$y,$r,$r,270,90)
        $p.AddArc($x+$width-$r,$y+$height-$r,$r,$r,0,90)
        $p.AddArc($x,$y+$height-$r,$r,$r,90,90)
        $p.CloseFigure()
        $p
    }
    $tile = New-CornerPath 8 8 240 240 106
    $brush=[Drawing.Drawing2D.LinearGradientBrush]::new([Drawing.Point]::new(50,0),[Drawing.Point]::new(187,248),[Drawing.Color]::FromArgb(40,162,255),[Drawing.Color]::FromArgb(13,57,177))
    $g.FillPath($brush,$tile)
    $g.DrawPath([Drawing.Pen]::new([Drawing.Color]::FromArgb(130,192,226,255),4),$tile)
    $white=[Drawing.Brushes]::White
    $g.FillPath($white,(New-CornerPath 42 48 172 149 36))
    $g.FillPath([Drawing.SolidBrush]::new([Drawing.Color]::FromArgb(217,236,255)),(New-CornerPath 42 48 172 40 30))
    $g.FillRectangle([Drawing.Brushes]::AliceBlue,42,66,172,18)
    foreach($x in 57,76,95){$g.FillEllipse($brush,$x,61,11,11)}
    $g.FillPolygon($brush,[Drawing.Point[]]@([Drawing.Point]::new(105,101),[Drawing.Point]::new(166,137),[Drawing.Point]::new(105,173)))
    $g.FillRectangle([Drawing.Brushes]::Aqua,62,215,132,5)
    foreach($x in 59,117,185){$g.FillEllipse($white,$x,209,17,17)}
    $scaled = [Drawing.Bitmap]::new($size,$size)
    $gx=[Drawing.Graphics]::FromImage($scaled)
    $gx.InterpolationMode='HighQualityBicubic'
    $gx.DrawImage($bmp,0,0,$size,$size)
    $s=[IO.MemoryStream]::new()
    $scaled.Save($s,[Drawing.Imaging.ImageFormat]::Png)
    $data=$s.ToArray()
    $blobs+=,($data)
    $w.Write([byte]($size%256));$w.Write([byte]($size%256));$w.Write([uint16]0)
    $w.Write([uint16]1);$w.Write([uint16]32)
    $w.Write([int32]$data.Length);$w.Write([int32]$offset)
    $offset+=$data.Length
    $s.Dispose();$gx.Dispose();$scaled.Dispose();$g.Dispose();$bmp.Dispose()
}
foreach($data in $blobs){$w.Write([byte[]]$data)}
$w.Close()
