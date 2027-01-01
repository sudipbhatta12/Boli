import os, tempfile, sys


def run():
    with tempfile.TemporaryDirectory() as d:
        os.environ["BOLI_HOME"] = d
        from engine import cmd, save_audio, rows, read, HOME

        assert (
            cmd("F", text="first call Raj second send the note")
            == "1. Call Raj\n2. Send the note"
        )
        assert "२" in cmd("F", text="२ दिनपछि भेटौँ")
        for _ in range(12):
            save_audio([bytes(3200)])
        assert len(rows()) == 10
        a = rows()[0]
        cmd("S", a.name, "Test\tनेपाली")
        cmd("S", a.name, "Test\tSecond")
        cmd("U", a.name)
        assert read(a / "transcript.txt") == "नेपाली"
        n = cmd("N", text="Note\nनेपाली")
        cmd("D", a.name)
        assert read(HOME / "notes" / (n + ".txt")) == "Note\nनेपाली"
        if "--audio" in sys.argv:
            from engine import Speech, imported

            s = Speech()
            try:
                t = s.transcribe(imported(sys.argv[sys.argv.index("--audio") + 1]), "I")
                assert "सेना" in t
                t = s.transcribe(imported(sys.argv[sys.argv.index("--audio") + 2]), "E")
                assert "Americans" in t
            finally:
                s.stop()
        if "--ui" in sys.argv:
            from desktop import App

            a = App(test=True)
            for page in a.pages:
                a.show(page)
                a.root.update()
            a.root.destroy()
        print("Passed")


if __name__ == "__main__":
    run()
