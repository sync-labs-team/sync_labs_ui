param(
    [Parameter(Mandatory=$true)][int]$OwnedPid,
    [Parameter(Mandatory=$true)][string]$ExpectedExe,
    [Parameter(Mandatory=$true)][string]$OutputDir
)
$ErrorActionPreference='Stop'
# One known synthetic child process only. Never use desktop/root automation or screen capture.
$exe=(Resolve-Path -LiteralPath $ExpectedExe).Path
$p=Get-Process -Id $OwnedPid -ErrorAction Stop
if($p.HasExited -or $p.Path -ine $exe){throw 'Owned PID/executable mismatch'}
$hwnd=$p.MainWindowHandle
if($hwnd -eq [IntPtr]::Zero){throw 'Owned main HWND not available'}
if(!(Test-Path -LiteralPath $OutputDir -PathType Container)){throw 'Expected new task-owned output directory'}
if((Test-Path -LiteralPath (Join-Path $OutputDir 'owned-window.json')) -or (Test-Path -LiteralPath (Join-Path $OutputDir 'owned-client.png'))){throw 'Output exists'}
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes,System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
public static class OwnedQualificationWindow {
    [StructLayout(LayoutKind.Sequential)] public struct RECT {public int left,top,right,bottom;}
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd,out RECT rect);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd,IntPtr hdc,uint flags);
}
"@
function Confirm-Owner {
    $owner=[uint32]0
    $thread=[OwnedQualificationWindow]::GetWindowThreadProcessId($hwnd,[ref]$owner)
    $process=Get-Process -Id $OwnedPid -ErrorAction Stop
    if($thread -eq 0 -or $owner -ne $OwnedPid -or $process.Path -ine $exe -or $process.HasExited){throw 'Owned HWND/PID no longer valid'}
}
Confirm-Owner
$record=[ordered]@{pid=$OwnedPid;hwnd=$hwnd.ToInt64();visible=[OwnedQualificationWindow]::IsWindowVisible($hwnd);uia='unproven';pixels='unproven';nodes=@()}
try {
    $root=[System.Windows.Automation.AutomationElement]::FromHandle($hwnd)
    if($null -eq $root -or $root.Current.ProcessId -ne $OwnedPid){throw 'UIA owner mismatch'}
    $filter=[System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ProcessIdProperty,$OwnedPid)
    $items=$root.FindAll([System.Windows.Automation.TreeScope]::Descendants,$filter)
    if($items.Count -gt 5000){throw 'UIA node limit exceeded'}
    $nodes=[System.Collections.Generic.List[object]]::new()
    foreach($el in $items){
        if($el.Current.ProcessId -ne $OwnedPid){continue}
        $value=$null;$readonly=$null;$pattern=$null
        $valuePattern=$el.TryGetCurrentPattern([System.Windows.Automation.ValuePattern]::Pattern,[ref]$pattern)
        if($valuePattern){$value=$pattern.Current.Value;$readonly=$pattern.Current.IsReadOnly}
        $pattern=$null;$invoke=$el.TryGetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern,[ref]$pattern)
        $nodes.Add([ordered]@{name=$el.Current.Name;key=$el.Current.AutomationId;role=$el.Current.ControlType.ProgrammaticName;enabled=$el.Current.IsEnabled;offscreen=$el.Current.IsOffscreen;focused=$el.Current.HasKeyboardFocus;invoke=$invoke;valuePattern=$valuePattern;value=$value;readOnly=$readonly})
    }
    $record.nodes=$nodes
    $record.uia=if($nodes.Count -gt 0){'owned-tree-observed'}else{'owned-tree-empty'}
} catch { $record.uia='unavailable';$record.uiaError=$_.Exception.GetType().Name }
try {
    Confirm-Owner
    $rect=New-Object OwnedQualificationWindow+RECT
    if(![OwnedQualificationWindow]::GetClientRect($hwnd,[ref]$rect)){throw 'GetClientRect failed'}
    $width=$rect.right-$rect.left;$height=$rect.bottom-$rect.top
    if($width -le 0 -or $height -le 0 -or $width -gt 4096 -or $height -gt 4096){throw 'Client bounds unsupported'}
    $record.width=$width;$record.height=$height;$record.dpi=[OwnedQualificationWindow]::GetDpiForWindow($hwnd)
    $bmp=[System.Drawing.Bitmap]::new($width,$height,[System.Drawing.Imaging.PixelFormat]::Format24bppRgb)
    try {
        $g=[System.Drawing.Graphics]::FromImage($bmp)
        try {
            $hdc=$g.GetHdc()
            try { $ok=[OwnedQualificationWindow]::PrintWindow($hwnd,$hdc,1) } finally { $g.ReleaseHdc($hdc) }
        } finally { $g.Dispose() }
        Confirm-Owner
        $record.printWindowReturn=$ok
        if($ok){
            $colors=[System.Collections.Generic.HashSet[int]]::new()
            for($x=0;$x -lt $width;$x+=[Math]::Max(1,[int]($width/64))){for($y=0;$y -lt $height;$y+=[Math]::Max(1,[int]($height/64))){[void]$colors.Add($bmp.GetPixel($x,$y).ToArgb())}}
            $bmp.Save((Join-Path $OutputDir 'owned-client.png'),[System.Drawing.Imaging.ImageFormat]::Png)
            $record.sampleColors=$colors.Count
            # Hybrid-only deterministic top-left tile diagnostic. Never infer from a generic nonuniform capture.
            $record.tileMatch=$false;$record.tileSamples=@()
            if($env:SYNC_UI_QUALIFICATION_MODE -eq 'hybrid' -and $record.dpi -gt 0){
                $scale=$record.dpi/96.0;$match=$true
                foreach($sample in @(@(4,12,21,25,31),@(12,12,21,25,31),@(48,12,68,181,170))){
                    $sx=[int]($sample[0]*$scale);$sy=[int]($sample[1]*$scale)
                    if($sx -ge $width -or $sy -ge $height){$match=$false;continue}
                    $actual=$bmp.GetPixel($sx,$sy)
                    $record.tileSamples+=,[ordered]@{x=$sx;y=$sy;r=$actual.R;g=$actual.G;b=$actual.B}
                    if([Math]::Abs([int]$actual.R-$sample[2]) -gt 2 -or [Math]::Abs([int]$actual.G-$sample[3]) -gt 2 -or [Math]::Abs([int]$actual.B-$sample[4]) -gt 2){$match=$false}
                }
                $record.tileMatch=$match -and $record.tileSamples.Count -eq 3
            }
            $record.pixels=if($colors.Count -gt 1){'owned-printwindow-nonuniform'}else{'owned-printwindow-uniform-unreliable'}
        } else { $record.pixels='owned-printwindow-failed' }
    } finally { $bmp.Dispose() }
} catch { $record.pixels='unavailable';$record.pixelError=$_.Exception.GetType().Name }
Confirm-Owner
$record | ConvertTo-Json -Depth 6 | Set-Content -LiteralPath (Join-Path $OutputDir 'owned-window.json') -Encoding utf8
