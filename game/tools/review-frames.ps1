[CmdletBinding()]
param(
    [Parameter(Mandatory)][string[]]$Frames,
    [ValidateRange(100,480)][int]$Width=280
)
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Drawing
$paths=@(Get-Item -Path $Frames | Where-Object { !$_.PSIsContainer } | Sort-Object FullName)
if (!$paths.Count) { throw 'No frames matched' }
$count=[Math]::Min(6,$paths.Count)
$cols=[Math]::Min(3,$count)
$height=[int]($Width * 0.64)
$sheet=[System.Drawing.Bitmap]::new($cols*$Width, [int]([Math]::Ceiling($count/$cols)*($height+20)))
$canvas=[System.Drawing.Graphics]::FromImage($sheet)
try {
    $canvas.Clear([System.Drawing.Color]::FromArgb(26,29,33))
    $canvas.InterpolationMode=[System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
    for($i=0;$i -lt $count;$i++) {
        $index=[int][Math]::Round($i*($paths.Count-1)/[Math]::Max(1,$count-1))
        $frame=[System.Drawing.Image]::FromFile($paths[$index].FullName)
        try {
            $x=($i%$cols)*$Width
            $y=[int][Math]::Floor($i/$cols)*($height+20)
            $scale=[Math]::Min($Width/$frame.Width,$height/$frame.Height)
            $w=[int]($frame.Width*$scale)
            $h=[int]($frame.Height*$scale)
            $canvas.DrawImage($frame,[int]($x+($Width-$w)/2),[int]($y+($height-$h)/2),$w,$h)
            $canvas.DrawString($paths[$index].Name,[System.Drawing.SystemFonts]::DefaultFont,[System.Drawing.Brushes]::White,[single]$x,[single]($y+$height))
        } finally { $frame.Dispose() }
    }
    $dir=New-Item -ItemType Directory -Force -Path "$(Split-Path $PSScriptRoot -Parent)/target/hearth-checks/reviews"
    $file=Join-Path $dir.FullName ("review-"+[guid]::NewGuid().ToString('N')+".png")
    $sheet.Save($file,[System.Drawing.Imaging.ImageFormat]::Png)
    Write-Output $file
} finally { $canvas.Dispose(); $sheet.Dispose() }
