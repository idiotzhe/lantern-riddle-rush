## 打包方式

``python -m nuitka --onefile --standalone --windows-console-mode=disable --include-data-dir=static=static --output-dir=build  main.py
``


python -m nuitka --onefile --standalone --windows-console-mode=disable --output-dir=build main.py


 nuitka --onefile --standalone --windows-console-mode=disable --noinclude-data-files=*.db --output-dir=build main.py

 nuitka --onefile --standalone  --macos-create-app-bundle --noinclude-data-files=*.db --output-dir=build main.py

