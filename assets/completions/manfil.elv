var manfil-completing = $false
var manfil-matcher = $edit:match-prefix~
if (has-key $edit:completion:matcher argument) {
	set manfil-matcher = $edit:completion:matcher[argument]
} elif (has-key $edit:completion:matcher '') {
	set manfil-matcher = $edit:completion:matcher['']
}

set edit:completion:matcher[argument] = {|seed|
	if $manfil-completing {
		set manfil-completing = $false
		each {|_| put $true }
	} else {
		$manfil-matcher $seed
	}
}

set edit:completion:arg-completer[manfil] = {|@words|
	var cands = [(manfil --completion=elvish -- $@words | from-lines)]
	put $@cands
	set manfil-completing = (> (count $cands) 0)
}
