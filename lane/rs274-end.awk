# Ends the output of LinuxCNC `rs274` at its first message about a file with no program end. With
# `-n 0` rs274 goes on after an error, reads the end of the file again, and prints the same message
# for ever. Exit status 3 says that it ended there. Our own filter over the printed text only (CamCraftLabs#663).
tolower($0) ~ /file ended with no percent sign/ {
  print
  if ((getline) > 0) print
  exit 3
}
{ print }
