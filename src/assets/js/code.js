/*jshint esversion: 6 */

const {remote} = require('electron');
const {clipboard} = require('electron');

document.getElementById('close').addEventListener('click', closeWindow);
document.getElementById('minimize').addEventListener('click', minimizeWindow);


function closeWindow() {
    var window = remote.getCurrentWindow();
    window.close();
}

function minimizeWindow() {
    var window = remote.getCurrentWindow();
    window.minimize();
}


//Function for ColorSteps

let vm = new Vue({
    el: 'main',
    mixins: [vueMixinColorFunctions],
    data: {
        min: 3,
        max: 17,
        delta: 10,
        steps: 10,
        color1: '#0EBEFF',
        color2: '#FF42B3'
    },
    computed: {
        colors() {
            return this.interpolateColors(this.color1, this.color2, this.steps);
        },
        visualSteps() {
            return (this.steps - 2);
        },
        visualStepsLabel() {
            return (this.visualSteps === 1 ? 'step' : 'steps');
        },
    },
    methods: {
        adjust(color) {
            const hex = this.rgbToHex(color[0], color[1], color[2]);
            return this.foregroundAdjust(hex);
        },
        setStyles(color) {
            return `background: rgb(${color}); color: ${this.adjust(color)}`;
        },
        colorName(color) {
            return this.rgbArrayToHex(color);
        },
        seeColor() {
            let eyeBtns = this.$refs.color;
            let thisColors = this.$refs.thisColor;

            for (let i = 0; i < eyeBtns.length; i++) {
                eyeBtns[i].addEventListener('click', function () {
                    thisColors[i].classList.add('shown');
                });
            }
        },
        closeColor() {
            let closeBtns = this.$refs.close;
            let thisColors = this.$refs.thisColor;

            for (let i = 0; i < closeBtns.length, i < thisColors.length; i++) {

                closeBtns[i].addEventListener('click', function () {
                    thisColors[i].classList.add('out');

                    setTimeout(function () {
                        thisColors[i].classList.remove('shown');
                        thisColors[i].classList.remove('out');
                    }, 1500);
                });

            }
        },
        copyColor() {
            let copiedBtns = this.$refs.copiedBtn;
            let copiedMsgs = this.$refs.copied;
            let colorCodes = this.$refs.colorCode;

            for (let i = 0; i < copiedBtns.length, i < copiedMsgs.length, i < colorCodes.length; i++) {

                copiedBtns[i].addEventListener('click', function (e) {


                    copiedMsgs[i].classList.add('shown');
                    clipboard.writeText(colorCodes[i].innerText);

                    setTimeout(function () {
                        copiedMsgs[i].classList.remove('shown');
                    }, 2000);
                });
            }
        }
    },
    watch: {
        colors: function () {
            console.log('Color DIV change');

            this.seeColor();
            this.closeColor();
            this.copyColor();
        },
        steps: function () {
            console.log('Color Step change');

            this.seeColor();
            this.closeColor();
            this.copyColor();

        }
    },
});

vm.seeColor();
vm.closeColor();
vm.copyColor();

/*
// Code pour ouvrir Modèle de couleur

    //Probleme avec le total des '.color' enregistré après changement d'étape dans les variables
    //Solution: réassigner les valeurs des variables après chaque modification du nombre d'étape
    
    var eyeBtns = document.querySelectorAll('.color');
    var closeBtns = document.querySelectorAll('.close');
    var thisColors = document.querySelectorAll('.thisColor');
    var copiedMsgs = document.querySelectorAll('.copied');
    var copiedBtns = document.querySelectorAll('#copiedBtn');
    var colorCodes = document.querySelectorAll('.colorCode');

    for ( let i=0; i < eyeBtns.length, i < closeBtns.length, i < thisColors.length, i < copiedBtns.length, i < copiedMsgs.length, i < colorCodes.length; i++) {

        /*
        eyeBtns[i].addEventListener('click', function () {
            thisColors[i].classList.add('shown');
        });
        

        copiedBtns[i].addEventListener('click', function(e) {

            
            copiedMsgs[i].classList.add('shown');
            clipboard.writeText(colorCodes[i].innerText);

            setTimeout(function() { 
                copiedMsgs[i].classList.remove('shown');
            }, 2000);
        });

        closeBtns[i].addEventListener('click', function () {
            thisColors[i].classList.add('out');

            setTimeout(function () {
                thisColors[i].classList.remove('shown');
                thisColors[i].classList.remove('out');
            }, 1500);
        });
    }
*/

// Code pour Couleur Aléatoire
var inputColor1 = document.querySelector('#color1');
var inputColor2 = document.querySelector('#color2');
var randomBtn1 = document.querySelector('#random1');
var randomBtn2 = document.querySelector('#random2');

function randomHexCode1() {
    let hexCode = '#' + (Math.random() * 0xFFFFFF << 0).toString(16);
    inputColor1.select();
    document.execCommand('copy');
    inputColor1.value = hexCode.toUpperCase();
    document.execCommand('paste');
    inputColor1.blur();

    clipboard.clear('Text');

}

function randomHexCode2() {
    let hexCode = '#' + (Math.random() * 0xFFFFFF << 0).toString(16);
    inputColor2.select();
    document.execCommand('copy');
    inputColor2.value = hexCode.toUpperCase();
    document.execCommand('paste');
    inputColor2.blur();

    clipboard.clear('Text');
}

randomBtn1.addEventListener('click', randomHexCode1);
randomBtn2.addEventListener('click', randomHexCode2);