# External DWG test fixture

The browser integration test downloads `arc_2013.dwg` from the public
[nextgis/dwg_samples](https://github.com/nextgis/dwg_samples) repository at pinned commit
`ff05d5a89ce123da511ed93c5fe5e6df85e02ab8`.

The upstream README describes these as AutoCAD DWG samples produced with AutoCAD 2016 and
lists DWG 2000, 2004, 2007, 2010, 2013 and R14 examples. The fixture is fetched during CI rather
than committed or packaged with Gander. The upstream repository does not state a separate
license for the sample drawing, so this project does not claim ownership or redistribute it.
