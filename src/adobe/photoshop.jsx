// Charge un nuancier dans le panneau, à la suite des autres.
function colorsteps(path) {
    try {
        var id = stringIDToTypeID;
        var swatches = new ActionReference();
        swatches.putProperty(id("property"), id("colors"));
        swatches.putEnumerated(id("application"), id("ordinal"), id("targetEnum"));
        var load = new ActionDescriptor();
        load.putReference(id("null"), swatches);
        load.putPath(id("to"), new File(path));
        load.putBoolean(id("append"), true);
        executeAction(id("set"), load, DialogModes.NO);
        return "ok";
    } catch (problem) {
        return "error: " + problem.message;
    }
}
