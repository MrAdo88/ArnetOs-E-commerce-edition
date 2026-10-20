/* Diavoorstelling tijdens de installatie van ARNET OS. */

import QtQuick 2.0;
import calamares.slideshow 1.0;

Presentation
{
    id: presentation

    Timer {
        interval: 15000
        repeat: true
        onTriggered: presentation.goToNextSlide()
    }

    component ArnetSlide: Slide {
        property string title
        property string body

        Rectangle {
            anchors.fill: parent
            color: "#0E1530"
        }
        Image {
            id: logo
            source: "logo.png"
            width: 96; height: 96
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: parent.top
            anchors.topMargin: 40
        }
        Text {
            id: heading
            text: parent.title
            color: "#14E0B5"
            font.pixelSize: 26
            font.bold: true
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: logo.bottom
            anchors.topMargin: 24
        }
        Text {
            text: parent.body
            color: "#F5F7FF"
            font.pixelSize: 16
            wrapMode: Text.WordWrap
            width: 560
            horizontalAlignment: Text.AlignHCenter
            anchors.horizontalCenter: parent.horizontalCenter
            anchors.top: heading.bottom
            anchors.topMargin: 16
        }
    }

    ArnetSlide {
        title: "Welkom bij ARNET OS"
        body: "Het besturingssysteem voor online ondernemers. De installatie gaat nu automatisch verder en duurt meestal 10 tot 20 minuten."
    }
    ArnetSlide {
        title: "Video en streaming"
        body: "Kdenlive, Shotcut en OBS Studio staan klaar om video's te monteren, shorts te maken en live te streamen."
    }
    ArnetSlide {
        title: "Ontwerp en kantoor"
        body: "GIMP, Inkscape, Krita en LibreOffice voor productfoto's, logo's, offertes en spreadsheets."
    }
    ArnetSlide {
        title: "Binnenkort: AI-agents"
        body: "Het ARNET Command Center en AI-agents voor marketing, boekhouding, facturatie en je webshop komen in een volgende versie."
    }
}
