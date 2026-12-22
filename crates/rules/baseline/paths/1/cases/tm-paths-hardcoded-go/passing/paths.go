// /Users/bob /home/ci ~/devlop/ codeteam-jj
package paths
import "fmt"
const root = "src"
func home(name string) string { return fmt.Sprintf("/home/%s/x", name) }
