# Native icon origin

The light document outline and opposing arrows take FileInfra’s recognizable
paper/transfer form as the primary reference, with precise geometry and a blue
inbound arrow. The source is [create_icons.py](../../../../scripts/create_icons.py)
and its generated [vector](../../../../config/app-icon.svg). Desktop containers
include optical small-size variants; the source PNG is opaque for mobile icon
catalogues. Android uses a safe-area foreground, neutral background and a
monochrome notification/tile mark. Native resource and installation names stay
unchanged. Run python3 scripts/create_icons.py to regenerate the assets.

The egui runtime window uses icon-desktop.png with transparent rounded rectangle corners matching the desktop ICO/ICNS silhouette. The opaque icon.png remains for mobile catalogues; document/arrow artwork is unchanged.
