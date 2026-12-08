slint::slint!
{
    #[edition = "1.19"]

    export component Led inherits Rectangle
    {
        in property <bool> allume: false;

        width: 30px;
        height: 30px;
        border-radius: 15px;
        background: allume ? red : lightgray;
    }
    
    export component PushButton inherits Rectangle
    {
        in-out property <bool> checked: false;

        callback toggled(bool);

        width: 30px;
        height: 30px;
        border-radius: 15px;
        background: black;

        Rectangle 
        {
            width: 26px;
            height: 26px;
            border-radius: 13px;
            x: 2px;
            y: 2px;
            background: lightblue;
        }

        TouchArea 
        {
            clicked => 
            {
                root.checked = !root.checked;
                root.toggled(root.checked);
            }
        }

    }

    import { Button, HorizontalBox, VerticalBox } from "std-widgets.slint";
     
    export component Fenetre inherits Window 
    {
        width: 800px;
        height: 400px;

        in property <bool> led1: false;
        in property <bool> led2: false;
        in property <bool> led3: false;
        in property <bool> led4: false;
        in property <bool> led5: false;
        in property <bool> led6: false;
        in property <bool> led7: false;
        in property <bool> led8: false;
        
        callback toggled1(bool);
        callback toggled2(bool);
        callback toggled3(bool);
        callback toggled4(bool);
        callback toggled5(bool);
        callback toggled6(bool);
        callback toggled7(bool);
        callback toggled8(bool);

        callback clicked1(bool);
        callback clicked2(bool);

        in property <string> decimal: "Décimal = 0";
        in property <string> octal: "Octal = 0";
        in property <string> hexadecimal: "Hexadecimal = 0";
        in property <string> binaire: "Binaire = 0";

        VerticalBox
        {
            HorizontalBox
            {
                vb1 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led1;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*128";
                        color: black;
                    }
                    pb1 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled1(self.checked);
                        }
                    }
                }

                vb2 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led2;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*64";
                        color: black;
                    }
                    pb2 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled2(self.checked);
                        }
                    }
                }

                vb3 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led3;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*32";
                        color: black;
                    }
                    pb3 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled3(self.checked);
                        }
                    }
                }

                vb4 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led4;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*16";
                        color: black;
                    }
                    pb4 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled4(self.checked);
                        }
                    }
                }

                vb5 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led5;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*8";
                        color: black;
                    }
                    pb5 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled5(self.checked);
                        }
                    }
                }

                vb6 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led6;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*4";
                        color: black;
                    }
                    pb6 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled6(self.checked);
                        }
                    }
                }

                vb7 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led7;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*2";
                        color: black;
                    }
                    pb7 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled7(self.checked);
                        }
                    }
                }

                vb8 := VerticalBox
                {
                    alignment: center;
                    height: 100px;
                    width: 60px;

                    Led
                    {
                        allume <=> led8;
                    }
                    Text
                    {
                        horizontal-alignment: center;
                        font-size: 15px;
                        text: "*1";
                        color: black;
                    }
                    pb8 := PushButton
                    {
                        checked: false;
                        toggled =>
                        {
                            root.toggled8(self.checked);
                        }
                    }
                }

                VerticalBox
                {
                    Button
                    {
                        text: "+1";
                        clicked =>
                        {
                            root.clicked1(self.checked);
                        }
                    }

                    Button
                    {
                        text: "-1";
                        clicked =>
                        {
                            root.clicked2(self.checked);
                        }
                    }

                }
            }

            VerticalLayout
            {
                padding-top: 30px;

                Text
                {
                    text <=> binaire;
                    font-size: 15pt;
                }
                Text
                {
                    text <=> decimal;
                    font-size: 15pt;
                }
                Text
                {
                    text <=> hexadecimal;
                    font-size: 15pt;
                }
                Text
                {
                    text <=> octal;
                    font-size: 15pt;
                }
            }
        }
    }
}

fn main()
{
    let fenetre = Fenetre::new().unwrap();

    let faible = fenetre.as_weak();
    fenetre.on_toggled1 ( move | actif | 
        {
            let ui = faible.upgrade().unwrap();
            ui.set_led1 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled2 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap();
            ui.set_led2 ( actif );
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled3 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap(); 
            ui.set_led3 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled4 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap();
            ui.set_led4 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled5 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap(); 
            ui.set_led5 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled6 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap();
            ui.set_led6 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled7 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap();
            ui.set_led7 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_toggled8 ( move | actif | 
        { 
            let ui = faible.upgrade().unwrap(); 
            ui.set_led8 ( actif ); 
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_clicked1 ( move |_| 
        {
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            if registre < 255 
            { 
                registre += 1;
            }
            set_leds ( &registre, &faible );
            set_textes ( &registre, &faible );
        } );

    let faible = fenetre.as_weak();
    fenetre.on_clicked2 ( move |_| 
        {
            let mut registre = 0;
            get_leds ( &mut registre, &faible );
            if registre >0
            {
                registre -= 1;
            }
            set_leds ( &registre, &faible );
            set_textes ( &registre, &faible );
        } );

    fenetre.run().unwrap();
}

fn get_leds ( registre: &mut u8, faible: &slint::Weak<Fenetre> )
{
    let ui = faible.upgrade().unwrap();
    let mut masque: u8 = 0b10000000;
    if ui.get_led1() { *registre |= masque }
    masque >>= 1;
    if ui.get_led2() { *registre |= masque }
    masque >>= 1;
    if ui.get_led3() { *registre |= masque }
    masque >>= 1;
    if ui.get_led4() { *registre |= masque }
    masque >>= 1;
    if ui.get_led5() { *registre |= masque }
    masque >>= 1;
    if ui.get_led6() { *registre |= masque }
    masque >>= 1;
    if ui.get_led7() { *registre |= masque }
    masque >>= 1;
    if ui.get_led8() { *registre |= masque }
}

fn set_leds ( registre: &u8, faible: &slint::Weak<Fenetre> )
{
    let ui = faible.upgrade().unwrap();
    let mut masque: u8 = 0b10000000;
    ui.set_led1 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led2 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led3 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led4 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led5 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led6 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led7 ( *registre & masque != 0 );
    masque >>= 1;
    ui.set_led8 ( *registre & masque != 0 );
}

fn set_textes ( registre: &u8, faible: &slint::Weak<Fenetre> )
{
    let ui = faible.upgrade().unwrap();
    let s = format!( "Binaire {:0>8b}", registre );
    ui.set_binaire ( s.into() );
    let s = format!( "Décimal {}", registre );
    ui.set_decimal ( s.into() );
    let s = format!( "Hexadécimal {:0>2X}", registre );
    ui.set_hexadecimal ( s.into() );
    let s = format!( "Octal {:0>3o}", registre );
    ui.set_octal ( s.into() );
}
