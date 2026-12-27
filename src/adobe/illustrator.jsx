// Range les couleurs dans un groupe du document ouvert, ou d'un nouveau.
// `same` : ce groupe porte un nom choisi, un nouvel envoi le met donc au jour.
// Rien n'est jamais retiré : un dessin peut s'en servir.
function colorsteps(title, same, colors) {
    function find(list, name) {
        try {
            return list.getByName(name);
        } catch (absent) {
            return null;
        }
    }

    // Le nom, ou le premier qui reste libre : « Nom (2) », « Nom (3) »...
    function free(list, name) {
        var tried = name;
        for (var n = 2; find(list, tried); n++) tried = name + " (" + n + ")";
        return tried;
    }

    // Un document fait pour l'impression refuse le RVB.
    function paint(rgb) {
        var color;
        if (doc.documentColorSpace == DocumentColorSpace.CMYK) {
            var inks = app.convertSampleColor(
                ImageColorSpace.RGB, rgb, ImageColorSpace.CMYK, ColorConvertPurpose.defaultpurpose
            );
            color = new CMYKColor();
            color.cyan = inks[0];
            color.magenta = inks[1];
            color.yellow = inks[2];
            color.black = inks[3];
        } else {
            color = new RGBColor();
            color.red = rgb[0];
            color.green = rgb[1];
            color.blue = rgb[2];
        }
        return color;
    }

    try {
        if (app.documents.length === 0) app.documents.add(DocumentColorSpace.RGB);
        var doc = app.activeDocument;

        var group = same ? find(doc.swatchGroups, title) : null;
        var known = group !== null;
        if (!known) {
            title = free(doc.swatchGroups, title);
            group = doc.swatchGroups.add();
            group.name = title;
        }

        // Le vrai nom des couleurs du groupe : ailleurs, un autre nuancier peut
        // avoir pris le leur en premier.
        var ours = {};
        var swatches = known ? group.getAllSwatches() : [];
        for (var s = 0; s < swatches.length; s++) {
            ours[swatches[s].name.replace(/ \(\d+\)$/, "")] = swatches[s].name;
        }

        for (var i = 0; i < colors.length; i++) {
            var name = colors[i][0];
            var spot = ours.hasOwnProperty(name) ? find(doc.spots, ours[name]) : null;
            if (!spot) {
                spot = doc.spots.add();
                spot.name = free(doc.swatches, name);
                // Une couleur globale : la changer change tout le dessin.
                spot.colorType = ColorModel.PROCESS;
                group.addSpot(spot);
            }
            spot.color = paint(colors[i][1]);
        }

        return "ok";
    } catch (problem) {
        return "error: " + problem.message;
    }
}
